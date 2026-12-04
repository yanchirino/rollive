use rollive_setup::{MonitorId, Projector, ProjectorPlacement, WindowGeometry};
use tauri::{
    AppHandle, Manager, Monitor, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

use super::error::Result;
use super::monitor_choice::monitor_choice;
use super::projector_hub::ProjectorHub;
use super::projector_label::PROJECTOR_LABEL_PREFIX;
use crate::setups::commands::SetupState;
use crate::shared::lock;

const APP_PAGE: &str = "index.html";
/// Where a projector opens in a window when nothing says otherwise.
pub const DEFAULT_GEOMETRY: WindowGeometry = WindowGeometry {
    x: 80,
    y: 80,
    width: 960,
    height: 540,
};

fn monitor_id(monitor: &Monitor) -> MonitorId {
    MonitorId {
        name: monitor.name().cloned().unwrap_or_default(),
        x: monitor.position().x,
        y: monitor.position().y,
    }
}

/// Every display, by name and position.
pub fn monitors(app: &AppHandle) -> Vec<MonitorId> {
    app.available_monitors()
        .unwrap_or_default()
        .iter()
        .map(monitor_id)
        .collect()
}

/// Opens a projector window: full screen on its display if that display is still there,
/// otherwise in a window. Its surface is made on the main thread and handed to the renderer.
pub fn open(app: &AppHandle, projector: &Projector) -> Result<String> {
    let hub = app.state::<ProjectorHub>().inner().clone();
    let label = format!("{PROJECTOR_LABEL_PREFIX}{}", hub.next_id());
    let screens = app.available_monitors().unwrap_or_default();
    let available: Vec<MonitorId> = screens.iter().map(monitor_id).collect();
    let (screen, geometry) = match &projector.placement {
        ProjectorPlacement::Monitor(saved) => (monitor_choice(saved, &available), DEFAULT_GEOMETRY),
        ProjectorPlacement::Window(geometry) => (None, *geometry),
    };
    let window = WebviewWindowBuilder::new(app, &label, WebviewUrl::App(APP_PAGE.into()))
        .title(app.package_info().name.clone())
        .inner_size(f64::from(geometry.width), f64::from(geometry.height))
        .position(f64::from(geometry.x), f64::from(geometry.y))
        .transparent(true)
        .build()?;
    let placement = match screen {
        Some(index) => {
            window.set_position(*screens[index].position())?;
            window.set_fullscreen(true)?;
            ProjectorPlacement::Monitor(available[index].clone())
        }
        None => ProjectorPlacement::Window(geometry),
    };
    let size = window.inner_size().map_or((1, 1), |s| (s.width, s.height));
    hub.open(
        &label,
        Projector {
            kind: projector.kind,
            placement,
        },
        size,
    );
    watch(app, &window, &label);
    let surface_window = window.clone();
    let surface_label = label.clone();
    let surfaces = hub.clone();
    app.run_on_main_thread(move || {
        let Some(instance) = surfaces.instance() else {
            return;
        };
        if let Ok(surface) = instance.create_surface(surface_window) {
            surfaces.attach(&surface_label, surface);
        }
    })?;
    save(app)?;
    Ok(label)
}

/// Follows the window: its size for the renderer, its place for the setup, and the user
/// closing it.
fn watch(app: &AppHandle, window: &WebviewWindow, label: &str) {
    let app = app.clone();
    let label = label.to_owned();
    let observed = window.clone();
    window.on_window_event(move |event| {
        let hub = app.state::<ProjectorHub>();
        match event {
            WindowEvent::Resized(size) => {
                hub.resize(&label, (size.width, size.height));
                hub.set_shown(&label, is_shown(&observed));
            }
            WindowEvent::Focused(_) => hub.set_shown(&label, is_shown(&observed)),
            WindowEvent::Moved(_) if !observed.is_fullscreen().unwrap_or(false) => {
                if let Some(geometry) = geometry(&observed) {
                    hub.place(&label, ProjectorPlacement::Window(geometry));
                    let _ = save(&app);
                }
            }
            WindowEvent::CloseRequested { .. } if hub.close(&label).is_some() => {
                let _ = save(&app);
            }
            _ => {}
        }
    });
}

fn is_shown(window: &WebviewWindow) -> bool {
    !window.is_minimized().unwrap_or(false) && window.is_visible().unwrap_or(true)
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "window geometry in logical pixels fits"
)]
fn geometry(window: &WebviewWindow) -> Option<WindowGeometry> {
    let scale = window.scale_factor().ok()?;
    let position = window.outer_position().ok()?.to_logical::<f64>(scale);
    let size = window.inner_size().ok()?.to_logical::<f64>(scale);
    Some(WindowGeometry {
        x: position.x.round() as i32,
        y: position.y.round() as i32,
        width: size.width.round() as u32,
        height: size.height.round() as u32,
    })
}

/// Writes the open projectors into the active setup.
pub fn save(app: &AppHandle) -> Result<()> {
    let projectors = app.state::<ProjectorHub>().projectors();
    lock(&app.state::<SetupState>()).configure(|setup| setup.projectors = projectors)?;
    Ok(())
}

fn destroy(app: &AppHandle, label: &str) -> tauri::Result<()> {
    app.state::<ProjectorHub>().close(label);
    app.get_webview_window(label)
        .map_or(Ok(()), |window| window.destroy())
}

/// Closes one projector window at the user's request.
pub fn close(app: &AppHandle, label: &str) -> Result<()> {
    destroy(app, label)?;
    save(app)
}

/// Closes every projector window without changing what the setup remembers, as when another
/// setup is activated or the app quits.
pub fn close_all(app: &AppHandle) {
    for label in app.state::<ProjectorHub>().labels() {
        let _ = destroy(app, &label);
    }
}

/// Opens again the projectors the active setup was saved with.
pub fn reopen(app: &AppHandle) {
    close_all(app);
    let saved = lock(&app.state::<SetupState>())
        .active()
        .map_or_else(Vec::new, |s| s.projectors.clone());
    for projector in &saved {
        if let Err(error) = open(app, projector) {
            tracing::warn!(%error, "projector could not reopen");
        }
    }
}
