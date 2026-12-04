#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;

use rollive_desktop::accounts;
use rollive_desktop::audio::{self, TalkHandle};
use rollive_desktop::browser::{self, BrowserHub};
use rollive_desktop::chat;
use rollive_desktop::devices;
use rollive_desktop::encoding;
use rollive_desktop::ext::{self, ExtCatalog, ExtHub};
use rollive_desktop::guests::{self, GuestHub};
use rollive_desktop::library;
use rollive_desktop::logs::{self, LogHandle};
use rollive_desktop::media::{self, MediaHub};
use rollive_desktop::preview;
use rollive_desktop::projector::{self, ProjectorHub};
use rollive_desktop::recording::{self, RecordingHandle};
use rollive_desktop::remote::{self, RemoteHub};
use rollive_desktop::replay::{self, ReplayHandle};
use rollive_desktop::setups::{self, SetupService};
use rollive_desktop::shared::lock;
use rollive_desktop::stats::{self, StatsProbe};
use rollive_desktop::streaming::{self, StreamingHandle};
use rollive_desktop::updates::{self, PendingUpdate};
use rollive_desktop::virtual_camera::{self, VirtualCameraHandle};
use rollive_desktop::wizard;
use tauri::{Manager, WindowEvent};

const SETUPS_DIR: &str = "setups";
const TEMPLATES_DIR: &str = "templates";
const PLUGINS_DIR: &str = "plugins";
const EXTENSIONS_DIR: &str = "extensions";
const BROWSER_DIR: &str = "browser";
const MAIN_WINDOW: &str = "main";

/// Folders that may hold interrupted recordings: the default one and the active setup's.
fn service_folders(
    state: &setups::commands::SetupState,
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
    app.manage(stats::commands::DiskFreeState::default());
    let window = app
        .get_webview_window(MAIN_WINDOW)
        .ok_or("main window missing")?;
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
    if let Some(setup) = lock(&app.state::<setups::commands::SetupState>()).active() {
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
    app.manage(RemoteHub::default());
    let remote_settings = lock(&app.state::<setups::commands::SetupState>())
        .prefs()
        .remote;
    remote::configure(app.handle(), remote_settings);
    let plugins = ExtHub::new(&app.path().app_data_dir()?.join(PLUGINS_DIR))?;
    let actions = app.handle().clone();
    let requester: rollive_remote::Handler =
        std::sync::Arc::new(move |action| remote::run_action(&actions, action));
    let _ = plugins.reload(&requester);
    app.manage(plugins);
    remote::watch(app.handle().clone());
    app.manage(Mutex::new(chat::ChatActions::default()));
    chat::start(app.handle());
    let movies = app.path().video_dir()?;
    let folders: Vec<_> = service_folders(&app.state::<setups::commands::SetupState>(), &movies);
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
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(PendingUpdate::default())
        .setup(setup)
        .invoke_handler(tauri::generate_handler![
            setups::commands::list_setups,
            setups::commands::active_setup,
            setups::commands::app_prefs,
            setups::commands::set_app_prefs,
            setups::commands::create_setup,
            setups::commands::duplicate_setup,
            setups::commands::rename_setup,
            setups::commands::delete_setup,
            setups::commands::import_setup,
            setups::commands::export_setup,
            setups::commands::activate_setup,
            setups::commands::apply_scene_command,
            setups::commands::undo,
            setups::commands::redo,
            setups::commands::set_setup_kind,
            setups::commands::set_source_audio,
            setups::commands::set_track_names,
            setups::commands::add_transition,
            setups::commands::rename_transition,
            setups::commands::configure_transition,
            setups::commands::remove_transition,
            setups::commands::set_current_transition,
            setups::commands::set_transition_duration,
            setups::commands::add_quick_transition,
            setups::commands::update_quick_transition,
            setups::commands::remove_quick_transition,
            setups::commands::run_quick_transition,
            setups::commands::move_tbar,
            setups::commands::release_tbar,
            setups::commands::set_studio_mode,
            setups::commands::unreadable_transitions,
            setups::commands::history_state,
            projector::commands::open_projector,
            projector::commands::close_projector,
            projector::commands::list_monitors,
            projector::commands::set_tile_labels,
            projector::commands::multiview_layout_cells,
            projector::commands::projector_click,
            setups::commands::set_hotkeys,
            setups::commands::set_output,
            setups::commands::default_hotkeys,
            stats::commands::system_stats,
            preview::commands::set_preview_layers,
            preview::commands::set_preview_enabled,
            preview::commands::source_sizes,
            preview::commands::available_filters,
            preview::commands::restart_capture,
            preview::commands::stopped_captures,
            preview::commands::capture_audio_sources,
            devices::commands::list_displays,
            devices::commands::list_windows,
            devices::commands::list_cameras,
            devices::commands::list_applications,
            devices::commands::audio_device_channels,
            devices::commands::camera_formats,
            devices::commands::list_audio_inputs,
            devices::commands::list_audio_outputs,
            devices::commands::list_fonts,
            recording::commands::start_recording,
            recording::commands::stop_recording,
            recording::commands::recording_status,
            recording::commands::set_recording_paused,
            recording::commands::add_marker,
            recording::commands::split_recording,
            encoding::commands::video_encoders,
            encoding::commands::encoder_defaults,
            encoding::commands::common_frame_rates,
            replay::commands::save_replay,
            replay::commands::start_replay_buffer,
            replay::commands::stop_replay_buffer,
            audio::commands::set_push,
            audio::commands::nvidia_audio_available,
            updates::commands::update_overview,
            updates::commands::check_for_update,
            updates::commands::install_update,
            updates::commands::cancel_update,
            streaming::commands::start_streaming,
            streaming::commands::stop_streaming,
            streaming::commands::streaming_status,
            streaming::commands::set_stream_key,
            streaming::commands::has_stream_key,
            streaming::commands::set_streamed_destinations,
            setups::commands::set_broadcast,
            wizard::commands::run_wizard,
            guests::commands::open_guests,
            guests::commands::close_guests,
            guests::commands::guest_room,
            guests::commands::set_guest_settings,
            guests::commands::admit_guest,
            guests::commands::remove_guest,
            guests::commands::send_guest_chat,
            guests::commands::set_tunnel_token,
            chat::commands::chat_accounts,
            accounts::commands::oauth_platforms,
            accounts::commands::connect_account,
            accounts::commands::disconnect_account,
            accounts::commands::search_categories,
            accounts::commands::apply_broadcast,
            chat::commands::send_chat,
            chat::commands::delete_chat_message,
            chat::commands::timeout_chat_user,
            wizard::commands::apply_recommendation,
            logs::commands::open_logs,
            remote::commands::set_remote_password,
            remote::commands::remote_connection,
            ext::commands::plugins,
            ext::commands::extensions,
            ext::commands::install_extension,
            ext::commands::remove_extension,
            ext::commands::reload_plugins,
            ext::commands::open_plugins,
            virtual_camera::commands::virtual_camera_status,
            virtual_camera::commands::start_virtual_camera,
            virtual_camera::commands::stop_virtual_camera,
            virtual_camera::commands::set_virtual_camera_output,
            virtual_camera::commands::open_camera_extension_settings,
            library::commands::list_recordings,
            library::commands::recordings_storage,
            library::commands::recording_thumbnail,
            library::commands::export_recording,
            library::commands::delete_recording,
            media::commands::media_play_pause,
            media::commands::media_restart,
            media::commands::media_stop,
            media::commands::media_seek,
            media::commands::media_next,
            media::commands::media_previous,
            media::commands::media_hotkey,
            media::commands::media_statuses,
            browser::commands::browser_available,
            browser::commands::browser_refresh,
            browser::commands::browser_interact,
        ])
        .build(tauri::generate_context!())
        .expect("failed to run Rollive")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit)
                && let Some(state) = app.try_state::<setups::commands::SetupState>()
            {
                lock(&state).flush();
            }
        });
}
