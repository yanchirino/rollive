use super::payload::KickBadge;
use crate::badge::Badge;
use crate::badge_role::BadgeRole;

pub fn badge(badge: KickBadge) -> Badge {
    let role = match badge.kind.as_str() {
        "broadcaster" => BadgeRole::Owner,
        "moderator" => BadgeRole::Moderator,
        "vip" => BadgeRole::Vip,
        "subscriber" | "founder" => BadgeRole::Member,
        "verified" => BadgeRole::Verified,
        _ => BadgeRole::Other,
    };
    Badge {
        role,
        label: badge.text,
        image: None,
    }
}
