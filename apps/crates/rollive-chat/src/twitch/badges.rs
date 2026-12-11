use crate::badge::Badge;
use crate::badge_role::BadgeRole;

/// Badges from the `badges` tag, `set/version,set/version`, as `(set, version)` pairs.
pub fn pairs(tag: Option<&str>) -> Vec<(&str, &str)> {
    tag.unwrap_or_default()
        .split(',')
        .filter_map(|badge| badge.split_once('/'))
        .collect()
}

pub fn badge(set: &str, image: Option<String>) -> Badge {
    let role = match set {
        "broadcaster" => BadgeRole::Owner,
        "moderator" => BadgeRole::Moderator,
        "vip" => BadgeRole::Vip,
        "subscriber" | "founder" => BadgeRole::Member,
        "partner" => BadgeRole::Verified,
        _ => BadgeRole::Other,
    };
    Badge {
        role,
        label: set.to_string(),
        image,
    }
}
