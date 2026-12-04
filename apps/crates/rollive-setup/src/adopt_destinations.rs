use uuid::Uuid;

use crate::destination::Destination;
use crate::platform::Platform;
use crate::setup::Setup;

/// Moves the destinations an older setup carried into the app-wide list: one account per
/// platform, so a platform already there absorbs the setup's own; custom ones are kept by id.
/// Returns whether anything changed.
pub fn adopt_destinations(all: &mut Vec<Destination>, setup: &mut Setup) -> bool {
    if setup.imported_destinations.is_empty() {
        return false;
    }
    for imported in std::mem::take(&mut setup.imported_destinations) {
        let existing = all.iter().find(|d| {
            d.id == imported.id
                || (d.platform != Platform::Custom && d.platform == imported.platform)
        });
        let id: Uuid = if let Some(d) = existing {
            d.id
        } else {
            all.push(imported.clone());
            imported.id
        };
        for used in &mut setup.destinations {
            if *used == imported.id {
                *used = id;
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    setup.destinations.retain(|id| seen.insert(*id));
    true
}
