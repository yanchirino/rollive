const SPACE: &str = " ";
const UNDERSCORE: &str = "_";

/// `prefix`, the formatted name and `suffix`, joined by a space (or an underscore without
/// spaces); empty parts are left out.
pub fn replay_name(prefix: &str, formatted: &str, suffix: &str, allow_spaces: bool) -> String {
    let separator = if allow_spaces { SPACE } else { UNDERSCORE };
    let name = [prefix, formatted, suffix]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(separator);
    if allow_spaces {
        name
    } else {
        name.replace(SPACE, UNDERSCORE)
    }
}
