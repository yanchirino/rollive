use rollive_broadcast::Account;
use rollive_setup::{Destination, Platform};
use uuid::Uuid;

/// Points the platform's shared destination at `account`, creating it on first connection.
pub fn link_account(all: &mut Vec<Destination>, platform: Platform, account: &Account) -> Uuid {
    let index = all
        .iter()
        .position(|d| d.platform == platform)
        .unwrap_or_else(|| {
            all.push(Destination::new(platform, "", ""));
            all.len() - 1
        });
    let destination = &mut all[index];
    destination.name.clone_from(&account.name);
    destination.channel.clone_from(&account.channel);
    destination.id
}

/// Drops the platform's destination, returning the ids whose stored keys must go too.
pub fn unlink_account(all: &mut Vec<Destination>, platform: Platform) -> Vec<Uuid> {
    let removed = all
        .iter()
        .filter(|d| d.platform == platform)
        .map(|d| d.id)
        .collect();
    all.retain(|d| d.platform != platform);
    removed
}
