use super::payload::Author;
use crate::badge::Badge;
use crate::badge_role::BadgeRole;

pub fn of(author: &Author) -> Vec<Badge> {
    [
        (author.is_chat_owner, BadgeRole::Owner, "owner"),
        (author.is_chat_moderator, BadgeRole::Moderator, "moderator"),
        (author.is_chat_sponsor, BadgeRole::Member, "member"),
        (author.is_verified, BadgeRole::Verified, "verified"),
    ]
    .into_iter()
    .filter(|(has, ..)| *has)
    .map(|(_, role, label)| Badge {
        role,
        label: label.to_string(),
        image: None,
    })
    .collect()
}
