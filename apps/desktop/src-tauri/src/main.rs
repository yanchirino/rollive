#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;

use rollive_desktop::accounts;
use rollive_desktop::audio::{self, TalkHandle};
use rollive_desktop::browser::{self, BrowserHub};
use rollive_desktop::catalog;
use rollive_desktop::chat;
use rollive_desktop::chat_overlay;
use rollive_desktop::ext::{ExtCatalog, ExtHub};
use rollive_desktop::guests::GuestHub;
use rollive_desktop::logs::LogHandle;
use rollive_desktop::mcp::{self, McpHub};
use rollive_desktop::media::MediaHub;
use rollive_desktop::preview;
use rollive_desktop::projector::{self, ProjectorHub};
use rollive_desktop::recording::{self, RecordingHandle};
use rollive_desktop::remote::{self, RemoteHub};
use rollive_desktop::replay::ReplayHandle;
use rollive_desktop::setups::{self, SetupService};
use rollive_desktop::shared::lock;
use rollive_desktop::stats::{self, StatsProbe};
use rollive_desktop::streaming::StreamingHandle;
use rollive_desktop::updates::PendingUpdate;
use rollive_desktop::virtual_camera::VirtualCameraHandle;
use tauri::{Manager, WindowEvent};

const SETUPS_DIR: &str = "setups";
const TEMPLATES_DIR: &str = "templates";
const PLUGINS_DIR: &str = "plugins";
const EXTENSIONS_DIR: &str = "extensions";
const BROWSER_DIR: &str = "browser";
const MAIN_WINDOW: &str = "main";

/// Folders that may hold interrupted recordings: the default one and the active setup's.
fn service_folders(
    state: &setups::support::SetupState,
    movies: &std::path::Path,
) -> Vec<std::path::PathBuf> {
    let mut folders = vec![recording::default_recordings_dir(movies)];
    if let Some(setup) = lock(state).active() {
        folders.push(recording::recordings_dir(setup, movies));
    }
    folders.dedup();
    folders
}

fn open_extensions(app: &tauri::App) -> Result<ExtCatalog, Box<dyn std::error::Error>> {
    Ok(ExtCatalog::open(
        &app.path().app_data_dir()?.join(EXTENSIONS_DIR),
    )?)
}

/// The remote control and agent servers, each as the saved preferences leave it.
fn start_control_servers(app: &tauri::App) {
    app.manage(RemoteHub::default());
    app.manage(McpHub::default());
    let prefs = lock(&app.state::<setups::support::SetupState>())
        .prefs()
        .clone();
    remote::configure(app.handle(), prefs.remote);
    mcp::configure(app.handle(), prefs.mcp_enabled);
}

/// Wires services, the render thread, the audio engine and background tasks into the app.
fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let dir = app.path().app_data_dir()?.join(SETUPS_DIR);
    let service = SetupService::open(&dir)?;
    app.manage(LogHandle::init(
        &app.path().app_log_dir()?,
        service.prefs().log_level,
    )?);
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "Rollive started");
    service.seed_templates(&app.path().resource_dir()?.join(TEMPLATES_DIR))?;
    app.manage(service.feed());
    app.manage(Mutex::new(service));
    app.manage(Mutex::new(StatsProbe::new()?));
    app.manage(stats::support::DiskFreeState::default());
    let window = app
        .get_webview_window(MAIN_WINDOW)
        .ok_or("main window missing")?;
    #[cfg(target_os = "macos")]
    rollive_desktop::library::disable_picture_in_picture(&window)?;
    let recording_handle = RecordingHandle::default();
    app.manage(recording_handle.clone());
    let guest_hub = GuestHub::default();
    app.manage(guest_hub.clone());
    app.manage(StreamingHandle::default());
    app.manage(accounts::BroadcastState::default());
    let replay_handle = ReplayHandle::default();
    app.manage(replay_handle.clone());
    let pool = rollive_output::EncoderPool::default();
    app.manage(pool.clone());
    app.manage(VirtualCameraHandle::default());
    let talk_handle = TalkHandle::default();
    app.manage(talk_handle.clone());
    let main_thread = app.handle().clone();
    let pages = BrowserHub::new(
        std::sync::Arc::new(move |job| {
            let _ = main_thread.run_on_main_thread(job);
        }),
        app.path().app_data_dir()?.join(BROWSER_DIR),
    );
    pages.start();
    app.manage(pages);
    browser::watch(app.handle().clone());
    app.manage(Mutex::new(chat::ChatActions::default()));
    app.manage(chat::HistoryState::default());
    app.manage(chat_overlay::FeaturedQueueState::default());
    app.manage(chat_overlay::DrawnOverlays::default());
    let media_hub = MediaHub::default();
    app.manage(media_hub.clone());
    app.manage(ProjectorHub::default());
    app.manage(open_extensions(app)?);
    let handle = preview::start(
        app.handle().clone(),
        &window,
        recording_handle.clone(),
        guest_hub.clone(),
        replay_handle,
        pool.clone(),
    )?;
    let resized = handle.clone();
    let closing = app.handle().clone();
    window.on_window_event(move |event| match event {
        WindowEvent::Resized(size) => resized.resize((size.width, size.height)),
        // Projectors close with the main window without being forgotten by the setup.
        WindowEvent::CloseRequested { .. } => projector::close_all(&closing),
        _ => {}
    });
    if let Some(setup) = lock(&app.state::<setups::support::SetupState>()).active() {
        handle
            .transition()
            .set_unreadable(rollive_desktop::transition::unreadable_stingers(
                &setup.transitions,
            ));
    }
    app.manage(handle);
    projector::reopen(app.handle());
    audio::start(
        app.handle().clone(),
        recording_handle,
        pool,
        guest_hub,
        talk_handle,
        media_hub,
    );
    start_control_servers(app);
    let plugins = ExtHub::new(&app.path().app_data_dir()?.join(PLUGINS_DIR))?;
    let actions = app.handle().clone();
    let requester: rollive_remote::Handler =
        std::sync::Arc::new(move |action| remote::run_action(&actions, action));
    let _ = plugins.reload(&requester);
    app.manage(plugins);
    remote::watch(app.handle().clone());
    chat::start(app.handle());
    chat_overlay::start_featured_timer(app.handle());
    let movies = app.path().video_dir()?;
    let folders: Vec<_> = service_folders(&app.state::<setups::support::SetupState>(), &movies);
    std::thread::spawn(move || {
        for folder in folders {
            let _ = rollive_output::recover(&folder);
        }
    });
    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "registers every backend command in one list"
)]
fn main() {
    #[cfg(feature = "browser")]
    if let Some(code) = browser::run_subprocess() {
        std::process::exit(code);
    }
    if std::env::args().nth(1).as_deref() == Some(mcp::MCP_SUBCOMMAND) {
        std::process::exit(mcp::run_bridge());
    }
    // Dependencies enable both rustls backends, which leaves no implicit default and makes every
    // TLS client or server that relies on it panic.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(PendingUpdate::default())
        .setup(setup)
        .invoke_handler(tauri::generate_handler![
            catalog::invoke_operation::invoke_operation,
            projector::commands::projector_click,
            preview::commands::set_preview_layers,
            remote::commands::remote_connection,
        ])
        .build(tauri::generate_context!())
        .expect("failed to run Rollive")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit)
                && let Some(state) = app.try_state::<setups::support::SetupState>()
            {
                lock(&state).flush();
            }
        });
}
