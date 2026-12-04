use crate::window_info::WindowInfo;

/// Windows as «[App] Title», sorted by application then title ignoring case; untitled windows
/// only when `show_empty_names`.
pub fn window_list(windows: Vec<WindowInfo>, show_empty_names: bool) -> Vec<WindowInfo> {
    let mut list: Vec<WindowInfo> = windows
        .into_iter()
        .filter(|w| show_empty_names || !w.title.is_empty())
        .collect();
    list.sort_by_key(|w| (w.app.to_lowercase(), w.title.to_lowercase()));
    list
}
