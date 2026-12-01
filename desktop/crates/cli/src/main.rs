use std::process::ExitCode;

use clap::{Parser, Subcommand};
use jav_core::{
    crawl, parse_crawl_args, prepare_crawl, prepare_update, repair_posters, update_antiblock,
    CrawlArgs, EngineEvent, LogLevel,
};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

#[derive(Parser)]
#[command(name = "jav", version, about = "JAV 内容爬虫")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// 启动爬虫
    Crawl(CrawlArgs),
    /// 更新防屏蔽地址
    Update,
    /// 补全片库缺失封面
    RepairPosters(CrawlArgs),
}

fn wants_help(args: &[String]) -> bool {
    args.iter().any(|arg| arg == "--help" || arg == "-h")
}

#[tokio::main]
async fn main() -> ExitCode {
    let mut argv: Vec<String> = std::env::args().skip(1).collect();
    match argv.first().map(String::as_str) {
        Some("update") => {
            if wants_help(&argv[1..]) {
                let _ = Cli::parse_from(["jav", "update", "--help"]);
                ExitCode::SUCCESS
            } else {
                run_update().await
            }
        }
        Some("crawl") => {
            argv.remove(0);
            if wants_help(&argv) {
                let _ = Cli::parse_from(["jav", "crawl", "--help"]);
                ExitCode::SUCCESS
            } else {
                run_crawl(&argv).await
            }
        }
        Some("repair-posters") => {
            argv.remove(0);
            if wants_help(&argv) {
                let _ = Cli::parse_from(["jav", "repair-posters", "--help"]);
                ExitCode::SUCCESS
            } else {
                run_repair_posters(&argv).await
            }
        }
        Some("--help") | Some("-h") | Some("help") => {
            let _ = Cli::parse_from(["jav", "--help"]);
            ExitCode::SUCCESS
        }
        Some("--version") | Some("-V") => {
            println!("jav {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        _ => run_crawl(&argv).await,
    }
}

async fn run_crawl(args: &[String]) -> ExitCode {
    let parsed = match parse_crawl_args(args) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    let options = prepare_crawl(parsed);
    run_job(options.debug, |cancel, tx| {
        let options = options_clone(&options);
        async move { crawl(options, cancel, tx).await.map(|_| ()) }
    })
    .await
}

async fn run_update() -> ExitCode {
    let options = prepare_update();
    run_job(options.debug, |cancel, tx| {
        let options = options_clone(&options);
        async move { update_antiblock(options, cancel, tx).await.map(|_| ()) }
    })
    .await
}

async fn run_repair_posters(args: &[String]) -> ExitCode {
    let parsed = match parse_crawl_args(args) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    let options = prepare_crawl(parsed);
    run_job(options.debug, |cancel, tx| {
        let options = options_clone(&options);
        async move { repair_posters(options, cancel, tx).await.map(|_| ()) }
    })
    .await
}

fn options_clone(options: &jav_core::CrawlOptions) -> jav_core::CrawlOptions {
    options.clone()
}

async fn run_job<F, Fut>(debug: bool, start: F) -> ExitCode
where
    F: FnOnce(CancellationToken, mpsc::UnboundedSender<EngineEvent>) -> Fut,
    Fut: std::future::Future<Output = jav_core::Result<()>> + Send + 'static,
{
    let (tx, mut rx) = mpsc::unbounded_channel();
    let cancel = CancellationToken::new();
    let cancel_watch = cancel.clone();
    tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        cancel_watch.cancel();
    });
    let task = tokio::spawn(start(cancel, tx));
    while let Some(event) = rx.recv().await {
        match event {
            EngineEvent::Log { level, message } => {
                if level == LogLevel::Debug && !debug {
                    continue;
                }
                if matches!(level, LogLevel::Error) {
                    eprintln!("{message}");
                } else {
                    println!("{message}");
                }
            }
            EngineEvent::Progress(_) | EngineEvent::FilmSaved { .. } => {}
            EngineEvent::Failed { message } => eprintln!("{message}"),
            EngineEvent::Cancelled => println!("任务已停止"),
            EngineEvent::Finished { .. } => {}
        }
    }
    match task.await {
        Ok(Ok(())) => ExitCode::SUCCESS,
        Ok(Err(_)) => ExitCode::from(1),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(1)
        }
    }
}
