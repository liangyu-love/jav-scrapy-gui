use std::path::PathBuf;

use jav_core::{
    browser_missing_message, crawl, find_browser, load_gallery, parse_crawl_args, prepare_crawl,
    prepare_update, update_antiblock, CrawlProgress, EngineEvent, LogLevel,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

struct JobState {
    slot: std::sync::Mutex<Option<CancellationToken>>,
}

impl Default for JobState {
    fn default() -> Self {
        Self {
            slot: std::sync::Mutex::new(None),
        }
    }
}

impl JobState {
    fn try_begin(&self) -> Result<CancellationToken, String> {
        let mut slot = self.slot.lock().expect("job lock");
        if slot.is_some() {
            return Err("已有任务正在运行，请先停止或等待完成".into());
        }
        let token = CancellationToken::new();
        *slot = Some(token.clone());
        Ok(token)
    }

    fn finish(&self) {
        *self.slot.lock().expect("job lock") = None;
    }

    fn cancel(&self) -> bool {
        if let Some(token) = self.slot.lock().expect("job lock").as_ref() {
            token.cancel();
            true
        } else {
            false
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CommandResult {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    canceled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    already_running: Option<bool>,
    #[serde(rename = "filePath", skip_serializing_if = "Option::is_none")]
    file_path: Option<String>,
}

impl CommandResult {
    fn success() -> Self {
        Self {
            ok: true,
            error: None,
            canceled: None,
            already_running: None,
            file_path: None,
        }
    }

    fn fail(error: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: Some(error.into()),
            canceled: None,
            already_running: None,
            file_path: None,
        }
    }

    fn busy(error: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: Some(error.into()),
            canceled: None,
            already_running: Some(true),
            file_path: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct SavedDirs {
    #[serde(default, rename = "jav-gui-output-dir")]
    output_dir: String,
    #[serde(default, rename = "jav-gui-result-dir")]
    result_dir: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EnvStatus {
    system_proxy: Option<String>,
    antiblock_count: usize,
    browser_available: bool,
    default_output_dir: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProcessEvent {
    #[serde(rename = "type")]
    kind: String,
    message: String,
    timestamp: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    job_kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    progress: Option<CrawlProgress>,
    #[serde(skip_serializing_if = "Option::is_none")]
    saved_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    saved_total: Option<u64>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(JobState::default())
        .invoke_handler(tauri::generate_handler![
            select_output,
            open_path,
            open_external,
            start_crawl,
            start_update,
            stop_job,
            load_results,
            copy_text,
            save_file_dialog,
            write_file,
            load_saved_dirs,
            save_saved_dirs,
            get_env_status
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                if let Some(state) = window.try_state::<JobState>() {
                    state.cancel();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("启动窗口失败");
}

fn settings_file(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_config_dir().ok()?;
    Some(dir.join("settings.json"))
}

#[tauri::command]
fn get_env_status() -> EnvStatus {
    let system_proxy = jav_core::proxy::detect_system_proxy();
    let antiblock_count = jav_core::antiblock::load_anti_block_urls().len();
    let browser_available = find_browser().is_some();
    let default_output_dir = std::env::current_dir()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    EnvStatus {
        system_proxy,
        antiblock_count,
        browser_available,
        default_output_dir,
    }
}

#[tauri::command]
fn load_saved_dirs(app: AppHandle) -> SavedDirs {
    let Some(path) = settings_file(&app) else {
        return SavedDirs::default();
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return SavedDirs::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

#[tauri::command]
fn save_saved_dirs(
    app: AppHandle,
    output_dir: Option<String>,
    result_dir: Option<String>,
) -> CommandResult {
    let Some(path) = settings_file(&app) else {
        return CommandResult::fail("无法定位应用配置目录");
    };
    if let Some(parent) = path.parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            return CommandResult::fail(error.to_string());
        }
    }
    let mut current = load_saved_dirs(app);
    if let Some(output_dir) = output_dir {
        current.output_dir = output_dir;
    }
    if let Some(result_dir) = result_dir {
        current.result_dir = result_dir;
    }
    match serde_json::to_string_pretty(&current)
        .map_err(|error| error.to_string())
        .and_then(|json| std::fs::write(path, json).map_err(|error| error.to_string()))
    {
        Ok(()) => CommandResult::success(),
        Err(error) => CommandResult::fail(error),
    }
}

#[tauri::command]
async fn select_output() -> Option<String> {
    rfd::AsyncFileDialog::new()
        .set_title("选择输出目录")
        .pick_folder()
        .await
        .map(|handle| handle.path().to_string_lossy().to_string())
}

#[tauri::command]
fn open_path(target_path: String) -> CommandResult {
    if target_path.trim().is_empty() {
        return CommandResult::fail("输出目录为空");
    }
    match opener::open(&target_path) {
        Ok(()) => CommandResult::success(),
        Err(error) => CommandResult::fail(error.to_string()),
    }
}

#[tauri::command]
fn open_external(target_url: String) -> CommandResult {
    if target_url.trim().is_empty() {
        return CommandResult::fail("链接为空");
    }
    match opener::open(&target_url) {
        Ok(()) => CommandResult::success(),
        Err(error) => CommandResult::fail(error.to_string()),
    }
}

#[tauri::command]
fn copy_text(text: String) -> CommandResult {
    if text.trim().is_empty() {
        return CommandResult::fail("没有可复制的内容");
    }
    match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(text)) {
        Ok(()) => CommandResult::success(),
        Err(error) => CommandResult::fail(error.to_string()),
    }
}

#[tauri::command]
async fn save_file_dialog(default_name: Option<String>) -> CommandResult {
    let dialog = rfd::AsyncFileDialog::new()
        .set_title("导出磁力链接")
        .set_file_name(default_name.unwrap_or_else(|| "magnets.txt".into()))
        .add_filter("文本文件", &["txt"]);
    match dialog.save_file().await {
        Some(path) => CommandResult {
            ok: true,
            error: None,
            canceled: None,
            already_running: None,
            file_path: Some(path.path().to_string_lossy().to_string()),
        },
        None => CommandResult {
            ok: false,
            error: None,
            canceled: Some(true),
            already_running: None,
            file_path: None,
        },
    }
}

#[tauri::command]
async fn write_file(file_path: String, content: String) -> CommandResult {
    if file_path.trim().is_empty() {
        return CommandResult::fail("文件路径为空");
    }
    match tokio::fs::write(&file_path, content).await {
        Ok(()) => CommandResult::success(),
        Err(error) => CommandResult::fail(error.to_string()),
    }
}

#[tauri::command]
fn load_results(app: AppHandle, target_path: Option<String>) -> serde_json::Value {
    let dir = target_path
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    allow_result_dir(&app, &dir);
    serde_json::to_value(load_gallery(&dir)).unwrap_or_else(|error| {
        serde_json::json!({
            "ok": false,
            "error": error.to_string(),
            "outputDir": dir.display().to_string(),
            "total": 0,
            "items": []
        })
    })
}

#[tauri::command]
fn stop_job(state: State<'_, JobState>) -> CommandResult {
    if state.cancel() {
        CommandResult::success()
    } else {
        CommandResult::fail("没有正在运行的任务")
    }
}

#[tauri::command]
fn start_crawl(app: AppHandle, state: State<'_, JobState>, args: Vec<String>) -> CommandResult {
    let parsed = match parse_crawl_args(args) {
        Ok(parsed) => parsed,
        Err(error) => return CommandResult::fail(error),
    };
    let options = prepare_crawl(parsed);
    if options.cloudflare && find_browser().is_none() {
        return CommandResult::fail(browser_missing_message());
    }
    let token = match state.try_begin() {
        Ok(token) => token,
        Err(error) => return CommandResult::busy(error),
    };
    let debug = options.debug;
    spawn_job(app, token, "crawl", debug, move |cancel, tx| async move {
        crawl(options, cancel, tx).await.map(|_| ())
    });
    CommandResult::success()
}

#[tauri::command]
fn start_update(app: AppHandle, state: State<'_, JobState>) -> CommandResult {
    let options = prepare_update();
    let token = match state.try_begin() {
        Ok(token) => token,
        Err(error) => return CommandResult::busy(error),
    };
    spawn_job(app, token, "update", options.debug, move |cancel, tx| async move {
        update_antiblock(options, cancel, tx).await.map(|_| ())
    });
    CommandResult::success()
}

fn spawn_job<F, Fut>(
    app: AppHandle,
    cancel: CancellationToken,
    job_kind: &'static str,
    debug: bool,
    start: F,
) where
    F: FnOnce(CancellationToken, mpsc::UnboundedSender<EngineEvent>) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = jav_core::Result<()>> + Send + 'static,
{
    tauri::async_runtime::spawn(async move {
        let _guard = SlotGuard { app: app.clone() };
        let (tx, mut rx) = mpsc::unbounded_channel();
        let task = tokio::spawn(start(cancel, tx));
        while let Some(event) = rx.recv().await {
            emit_engine(&app, job_kind, debug, event);
        }
        if let Err(error) = task.await {
            emit_message(&app, "error", error.to_string(), Some(job_kind));
        }
    });
}

struct SlotGuard {
    app: AppHandle,
}

impl Drop for SlotGuard {
    fn drop(&mut self) {
        self.app.state::<JobState>().finish();
    }
}

fn emit_engine(app: &AppHandle, job_kind: &'static str, debug: bool, event: EngineEvent) {
    match event {
        EngineEvent::Log { level, message } => {
            if level == LogLevel::Debug && !debug {
                return;
            }
            let kind = match level {
                LogLevel::Error => "stderr",
                LogLevel::Warn => "warn",
                _ => "stdout",
            };
            emit_message(app, kind, message, Some(job_kind));
        }
        EngineEvent::Progress(progress) => {
            let _ = app.emit(
                "process-event",
                ProcessEvent {
                    kind: "progress".to_string(),
                    message: progress.last_title.clone().unwrap_or_default(),
                    timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                    job_kind: Some(job_kind.to_string()),
                    progress: Some(progress),
                    saved_code: None,
                    saved_total: None,
                },
            );
        }
        EngineEvent::FilmSaved { title, code, saved } => {
            let _ = app.emit(
                "process-event",
                ProcessEvent {
                    kind: "film_saved".to_string(),
                    message: title,
                    timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                    job_kind: Some(job_kind.to_string()),
                    progress: None,
                    saved_code: code,
                    saved_total: Some(saved),
                },
            );
        }
        EngineEvent::Failed { message } => emit_message(app, "error", message, Some(job_kind)),
        EngineEvent::Cancelled => emit_message(app, "stopped", "任务已停止", Some(job_kind)),
        EngineEvent::Finished { saved } => {
            let message = if job_kind == "update" {
                format!("防屏蔽地址更新完成，当前缓存共 {saved} 个")
            } else {
                format!("任务结束，写入 {saved} 条")
            };
            emit_message(app, "closed", message, Some(job_kind));
        }
    }
}

fn emit_message(
    app: &AppHandle,
    kind: &str,
    message: impl Into<String>,
    job_kind: Option<&str>,
) {
    let _ = app.emit(
        "process-event",
        ProcessEvent {
            kind: kind.to_string(),
            message: message.into(),
            timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
            job_kind: job_kind.map(str::to_string),
            progress: None,
            saved_code: None,
            saved_total: None,
        },
    );
}

fn allow_result_dir(app: &AppHandle, dir: &std::path::Path) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let scope = window.asset_protocol_scope();
    let _ = scope.allow_directory(dir, true);
}
