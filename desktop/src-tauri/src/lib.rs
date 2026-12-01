use std::path::PathBuf;

use jav_core::{
    browser_missing_message, crawl, delete_films, find_browser, load_gallery, parse_crawl_args,
    prepare_crawl, prepare_update, push_magnets, repair_posters, test_downloader,
    update_antiblock, update_film_flags, CrawlArgs, CrawlProgress, DownloaderConfig, EngineEvent,
    LogLevel,
};
use serde::{Deserialize, Serialize};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State,
};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

struct ActiveJob {
    token: CancellationToken,
    writing_dir: Option<PathBuf>,
}

struct JobState {
    slot: std::sync::Mutex<Option<ActiveJob>>,
}

struct SettingsLock(std::sync::Mutex<()>);

impl Default for SettingsLock {
    fn default() -> Self {
        Self(std::sync::Mutex::new(()))
    }
}

impl Default for JobState {
    fn default() -> Self {
        Self {
            slot: std::sync::Mutex::new(None),
        }
    }
}

impl JobState {
    fn try_begin(&self, writing_dir: Option<PathBuf>) -> Result<CancellationToken, String> {
        let mut slot = self.slot.lock().expect("job lock");
        if slot.is_some() {
            return Err("已有任务正在运行，请先停止或等待完成".into());
        }
        let token = CancellationToken::new();
        *slot = Some(ActiveJob {
            token: token.clone(),
            writing_dir,
        });
        Ok(token)
    }

    fn is_writing_dir(&self, dir: &std::path::Path) -> bool {
        let slot = self.slot.lock().expect("job lock");
        let Some(active) = slot.as_ref() else {
            return false;
        };
        let Some(writing) = active.writing_dir.as_ref() else {
            return false;
        };
        let a = std::fs::canonicalize(writing).unwrap_or_else(|_| writing.clone());
        let b = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        a == b
    }

    fn is_running(&self) -> bool {
        self.slot.lock().expect("job lock").is_some()
    }

    fn finish(&self) {
        *self.slot.lock().expect("job lock") = None;
    }

    fn cancel(&self) -> bool {
        if let Some(active) = self.slot.lock().expect("job lock").as_ref() {
            active.token.cancel();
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
    message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    canceled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    already_running: Option<bool>,
    #[serde(rename = "filePath", skip_serializing_if = "Option::is_none")]
    file_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<usize>,
}

impl CommandResult {
    fn success() -> Self {
        Self {
            ok: true,
            error: None,
            message: None,
            canceled: None,
            already_running: None,
            file_path: None,
            count: None,
        }
    }

    fn success_message(message: impl Into<String>) -> Self {
        Self {
            ok: true,
            error: None,
            message: Some(message.into()),
            canceled: None,
            already_running: None,
            file_path: None,
            count: None,
        }
    }

    fn fail(error: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: Some(error.into()),
            message: None,
            canceled: None,
            already_running: None,
            file_path: None,
            count: None,
        }
    }

    fn busy(error: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: Some(error.into()),
            message: None,
            canceled: None,
            already_running: Some(true),
            file_path: None,
            count: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CrawlHistoryEntry {
    #[serde(default)]
    label: String,
    #[serde(default)]
    input_mode: String,
    #[serde(default)]
    search: String,
    #[serde(default)]
    codes: String,
    #[serde(default)]
    limit: String,
    #[serde(default)]
    sort: String,
    #[serde(default)]
    uncensored: bool,
    #[serde(default)]
    sub_only: bool,
    #[serde(default)]
    output: String,
    #[serde(default)]
    timestamp: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppSettings {
    #[serde(default, rename = "jav-gui-output-dir")]
    output_dir: String,
    #[serde(default, rename = "jav-gui-result-dir")]
    result_dir: String,
    #[serde(default, rename = "recentDirs")]
    recent_dirs: Vec<String>,
    #[serde(default, rename = "crawlHistory")]
    crawl_history: Vec<CrawlHistoryEntry>,
    #[serde(default)]
    downloader: DownloaderConfig,
    #[serde(default = "default_true", rename = "closeToTray")]
    close_to_tray: bool,
    #[serde(default = "default_true", rename = "notifyOnComplete")]
    notify_on_complete: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            output_dir: String::new(),
            result_dir: String::new(),
            recent_dirs: Vec::new(),
            crawl_history: Vec::new(),
            downloader: DownloaderConfig::default(),
            close_to_tray: true,
            notify_on_complete: true,
        }
    }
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
        .manage(SettingsLock::default())
        .invoke_handler(tauri::generate_handler![
            select_output,
            open_path,
            open_external,
            start_crawl,
            start_update,
            start_repair_posters,
            stop_job,
            load_results,
            update_film_state,
            delete_films_cmd,
            copy_text,
            save_file_dialog,
            write_file,
            load_saved_dirs,
            save_saved_dirs,
            remove_recent_dir,
            save_crawl_history,
            save_downloader_config,
            save_desktop_prefs,
            test_downloader_cmd,
            push_to_downloader,
            get_env_status
        ])
        .setup(|app| {
            setup_system_tray(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                let settings = read_settings(app);
                let job_running = app
                    .try_state::<JobState>()
                    .map(|state| state.is_running())
                    .unwrap_or(false);
                if settings.close_to_tray && app.tray_by_id("main-tray").is_some() {
                    api.prevent_close();
                    let _ = window.hide();
                    if job_running && settings.notify_on_complete {
                        send_desktop_notification(
                            "JAV Studio 已转入后台运行",
                            "抓取任务仍在后台继续，点击系统托盘图标可随时恢复窗口。",
                        );
                    }
                } else if let Some(state) = app.try_state::<JobState>() {
                    state.cancel();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("启动窗口失败")
        .run(|app, event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } = event
            {
                show_main_window(app);
            }
            let _ = (app, event);
        });
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn setup_system_tray(app: &AppHandle) {
    let Ok(show_item) = MenuItem::with_id(app, "tray_show", "显示 JAV Studio", true, None::<&str>)
    else {
        return;
    };
    let Ok(hide_item) = MenuItem::with_id(app, "tray_hide", "隐藏到托盘", true, None::<&str>) else {
        return;
    };
    let Ok(quit_item) = MenuItem::with_id(app, "tray_quit", "彻底退出", true, None::<&str>) else {
        return;
    };
    let Ok(menu) = Menu::with_items(app, &[&show_item, &hide_item, &quit_item]) else {
        return;
    };

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .tooltip("JAV Studio")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "tray_show" => show_main_window(app),
            "tray_hide" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            "tray_quit" => {
                if let Some(state) = app.try_state::<JobState>() {
                    state.cancel();
                }
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }
    let _ = builder.build(app);
}

fn send_desktop_notification(title: &str, body: &str) {
    let title = title.replace(['\r', '\n'], " ");
    let body = body.replace(['\r', '\n'], " ");
    std::thread::spawn(move || {
        #[cfg(target_os = "macos")]
        {
            let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
            let script = format!(
                "display notification \"{}\" with title \"{}\"",
                esc(&body),
                esc(&title)
            );
            let _ = std::process::Command::new("osascript")
                .args(["-e", &script])
                .output();
        }
        #[cfg(target_os = "linux")]
        {
            let _ = std::process::Command::new("notify-send")
                .args([&title, &body])
                .output();
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            let esc = |s: &str| s.replace('\'', "''");
            let ps = format!(
                "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; \
                 $template = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); \
                 $texts = $template.GetElementsByTagName('text'); \
                 $texts.Item(0).AppendChild($template.CreateTextNode('{}')) > $null; \
                 $texts.Item(1).AppendChild($template.CreateTextNode('{}')) > $null; \
                 $toast = [Windows.UI.Notifications.ToastNotification]::new($template); \
                 [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('JAV Studio').Show($toast)",
                esc(&title),
                esc(&body)
            );
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let _ = std::process::Command::new("powershell")
                .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
    });
}

fn settings_file(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_config_dir().ok()?;
    Some(dir.join("settings.json"))
}

fn read_settings(app: &AppHandle) -> AppSettings {
    let Some(path) = settings_file(app) else {
        return AppSettings::default();
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return AppSettings::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn write_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let Some(path) = settings_file(app) else {
        return Err("无法定位应用配置目录".into());
    };
    let json = serde_json::to_string_pretty(settings).map_err(|error| error.to_string())?;
    jav_core::files::atomic_write_json(&path, &json).map_err(|error| error.to_string())
}

fn push_recent_dir(list: &mut Vec<String>, dir: &str) {
    let cleaned = dir.trim().trim_end_matches(['/', '\\']).to_string();
    if cleaned.is_empty() {
        return;
    }
    list.retain(|item| item.trim_end_matches(['/', '\\']) != cleaned);
    list.insert(0, cleaned);
    list.truncate(10);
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
fn load_saved_dirs(app: AppHandle) -> AppSettings {
    read_settings(&app)
}

#[tauri::command]
fn save_saved_dirs(
    app: AppHandle,
    lock: State<'_, SettingsLock>,
    output_dir: Option<String>,
    result_dir: Option<String>,
) -> CommandResult {
    let _guard = lock.0.lock().expect("settings lock");
    let mut current = read_settings(&app);
    if let Some(output_dir) = output_dir {
        current.output_dir = output_dir.clone();
        push_recent_dir(&mut current.recent_dirs, &output_dir);
    }
    if let Some(result_dir) = result_dir {
        current.result_dir = result_dir.clone();
        push_recent_dir(&mut current.recent_dirs, &result_dir);
    }
    match write_settings(&app, &current) {
        Ok(()) => CommandResult::success(),
        Err(error) => CommandResult::fail(error),
    }
}

#[tauri::command]
fn remove_recent_dir(
    app: AppHandle,
    lock: State<'_, SettingsLock>,
    dir: String,
) -> CommandResult {
    let _guard = lock.0.lock().expect("settings lock");
    let mut current = read_settings(&app);
    let cleaned = dir.trim().trim_end_matches(['/', '\\']);
    current
        .recent_dirs
        .retain(|item| item.trim_end_matches(['/', '\\']) != cleaned);
    match write_settings(&app, &current) {
        Ok(()) => CommandResult::success(),
        Err(error) => CommandResult::fail(error),
    }
}

#[tauri::command]
fn save_crawl_history(
    app: AppHandle,
    lock: State<'_, SettingsLock>,
    entry: CrawlHistoryEntry,
) -> CommandResult {
    let _guard = lock.0.lock().expect("settings lock");
    let mut current = read_settings(&app);
    current.crawl_history.retain(|item| {
        !(item.input_mode == entry.input_mode
            && item.search == entry.search
            && item.codes == entry.codes
            && item.output == entry.output
            && item.uncensored == entry.uncensored
            && item.sub_only == entry.sub_only)
    });
    current.crawl_history.insert(0, entry);
    current.crawl_history.truncate(12);
    match write_settings(&app, &current) {
        Ok(()) => CommandResult::success(),
        Err(error) => CommandResult::fail(error),
    }
}

#[tauri::command]
fn save_downloader_config(
    app: AppHandle,
    lock: State<'_, SettingsLock>,
    config: DownloaderConfig,
) -> CommandResult {
    let _guard = lock.0.lock().expect("settings lock");
    let mut current = read_settings(&app);
    current.downloader = config;
    match write_settings(&app, &current) {
        Ok(()) => CommandResult::success(),
        Err(error) => CommandResult::fail(error),
    }
}

#[tauri::command]
fn save_desktop_prefs(
    app: AppHandle,
    lock: State<'_, SettingsLock>,
    close_to_tray: Option<bool>,
    notify_on_complete: Option<bool>,
) -> CommandResult {
    let _guard = lock.0.lock().expect("settings lock");
    let mut current = read_settings(&app);
    if let Some(val) = close_to_tray {
        current.close_to_tray = val;
    }
    if let Some(val) = notify_on_complete {
        current.notify_on_complete = val;
    }
    match write_settings(&app, &current) {
        Ok(()) => CommandResult::success(),
        Err(error) => CommandResult::fail(error),
    }
}

#[tauri::command]
async fn test_downloader_cmd(config: DownloaderConfig) -> CommandResult {
    match test_downloader(&config).await {
        Ok(msg) => CommandResult::success_message(msg),
        Err(error) => CommandResult::fail(error.to_string()),
    }
}

#[tauri::command]
async fn push_to_downloader(
    app: AppHandle,
    config: Option<DownloaderConfig>,
    magnets: Vec<String>,
) -> CommandResult {
    let effective = config.unwrap_or_else(|| read_settings(&app).downloader);
    match push_magnets(&effective, &magnets).await {
        Ok(report) => CommandResult {
            ok: true,
            error: None,
            message: Some(report.message),
            canceled: None,
            already_running: None,
            file_path: None,
            count: Some(report.pushed),
        },
        Err(error) => CommandResult::fail(error.to_string()),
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
            message: None,
            canceled: None,
            already_running: None,
            file_path: Some(path.path().to_string_lossy().to_string()),
            count: None,
        },
        None => CommandResult {
            ok: false,
            error: None,
            message: None,
            canceled: Some(true),
            already_running: None,
            file_path: None,
            count: None,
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
fn update_film_state(
    state: State<'_, JobState>,
    target_path: String,
    title: String,
    favorite: Option<bool>,
    watched: Option<bool>,
    downloaded: Option<bool>,
) -> CommandResult {
    if target_path.trim().is_empty() {
        return CommandResult::fail("片库目录为空");
    }
    let dir = PathBuf::from(target_path);
    if state.is_writing_dir(&dir) {
        return CommandResult::busy("当前片库正在抓取写入中，请等待抓取结束后再修改状态");
    }
    match update_film_flags(dir.as_path(), &title, favorite, watched, downloaded) {
        Ok(true) => CommandResult::success(),
        Ok(false) => CommandResult::fail("未找到对应影片记录"),
        Err(error) => CommandResult::fail(error.to_string()),
    }
}

#[tauri::command]
fn delete_films_cmd(
    state: State<'_, JobState>,
    target_path: String,
    titles: Vec<String>,
    delete_posters: bool,
) -> CommandResult {
    if target_path.trim().is_empty() {
        return CommandResult::fail("片库目录为空");
    }
    let dir = PathBuf::from(target_path);
    if state.is_writing_dir(&dir) {
        return CommandResult::busy("当前片库正在抓取写入中，请先停止或等待完成后再删除");
    }
    match delete_films(dir.as_path(), &titles, delete_posters) {
        Ok(removed) => CommandResult {
            ok: true,
            error: None,
            message: Some(format!("已删除 {removed} 部影片")),
            canceled: None,
            already_running: None,
            file_path: None,
            count: Some(removed),
        },
        Err(error) => CommandResult::fail(error.to_string()),
    }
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
    let token = match state.try_begin(Some(options.output.clone())) {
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
    let token = match state.try_begin(None) {
        Ok(token) => token,
        Err(error) => return CommandResult::busy(error),
    };
    spawn_job(app, token, "update", options.debug, move |cancel, tx| async move {
        update_antiblock(options, cancel, tx).await.map(|_| ())
    });
    CommandResult::success()
}

#[tauri::command]
fn start_repair_posters(
    app: AppHandle,
    state: State<'_, JobState>,
    target_path: String,
    proxy: Option<String>,
    base: Option<String>,
    cookies: Option<String>,
    no_strict_ssl: Option<bool>,
) -> CommandResult {
    if target_path.trim().is_empty() {
        return CommandResult::fail("请先打开片库目录");
    }
    let args = CrawlArgs {
        output: Some(PathBuf::from(target_path)),
        proxy: proxy.filter(|v| !v.trim().is_empty()),
        base: base.filter(|v| !v.trim().is_empty()),
        cookies: cookies.filter(|v| !v.trim().is_empty()),
        no_strict_ssl: no_strict_ssl.unwrap_or(false),
        parallel: 2,
        ..CrawlArgs::default()
    };
    let options = prepare_crawl(args);
    let token = match state.try_begin(None) {
        Ok(token) => token,
        Err(error) => return CommandResult::busy(error),
    };
    spawn_job(app, token, "repair", options.debug, move |cancel, tx| async move {
        repair_posters(options, cancel, tx).await.map(|_| ())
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
        EngineEvent::Failed { message } => {
            if read_settings(app).notify_on_complete {
                send_desktop_notification("JAV Studio 任务出错", &message);
            }
            emit_message(app, "error", message, Some(job_kind));
        }
        EngineEvent::Cancelled => emit_message(app, "stopped", "任务已停止", Some(job_kind)),
        EngineEvent::Finished { saved } => {
            let message = match job_kind {
                "update" => format!("防屏蔽地址更新完成，当前缓存共 {saved} 个"),
                "repair" => format!("缺失封面补全完成，共补全 {saved} 张"),
                _ => format!("抓取完成，本次写入 {saved} 部影片"),
            };
            if read_settings(app).notify_on_complete {
                send_desktop_notification("JAV Studio 任务完成", &message);
            }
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
