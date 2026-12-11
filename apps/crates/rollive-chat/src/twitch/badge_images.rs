use std::collections::HashMap;

use serde::Deserialize;

/// Official badge images by `set/version`; channel badges override global ones.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BadgeImages(HashMap<String, String>);

#[derive(Debug, Deserialize)]
pub struct BadgeSet {
    set_id: String,
    versions: Vec<BadgeVersion>,
}

#[derive(Debug, Deserialize)]
struct BadgeVersion {
    id: String,
    image_url_2x: String,
}

impl BadgeImages {
    pub fn from_sets(sets: impl IntoIterator<Item = BadgeSet>) -> Self {
        Self(
            sets.into_iter()
                .flat_map(|set| {
                    set.versions.into_iter().map(move |version| {
                        (
                            format!("{}/{}", set.set_id, version.id),
                            version.image_url_2x,
                        )
                    })
                })
                .collect(),
        )
    }

    pub fn get(&self, set: &str, version: &str) -> Option<String> {
        self.0.get(&format!("{set}/{version}")).cloned()
    }
}
