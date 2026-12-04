use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use super::extension_kind::ExtensionKind;
use super::manifest_error::ManifestError;
use super::property_spec::PropertySpec;
use crate::runtime::ABI_VERSION;

const MAX_ID_LEN: usize = 64;
/// Largest side of a source picture, the same bound as colour sources.
pub(crate) const MAX_SOURCE_SIDE: u32 = 4096;
pub(crate) const MAX_SOURCE_FPS: u32 = 120;

/// What an extension declares about itself, read from its `rollive_manifest` export.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub abi: u32,
    /// Lowercase letters, digits, `.`, `-` and `_`; also the installed file name.
    pub id: String,
    pub name: String,
    pub version: String,
    pub kind: ExtensionKind,
    #[serde(default)]
    pub properties: Vec<PropertySpec>,
}

impl Manifest {
    pub fn parse(json: &[u8]) -> Result<Self, ManifestError> {
        let manifest: Self =
            serde_json::from_slice(json).map_err(|e| ManifestError::Malformed(e.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    fn validate(&self) -> Result<(), ManifestError> {
        if self.abi != ABI_VERSION {
            return Err(ManifestError::UnsupportedAbi(self.abi));
        }
        let id_ok = !self.id.is_empty()
            && self.id.len() <= MAX_ID_LEN
            && self.id.chars().all(|c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_')
            });
        if !id_ok {
            return Err(ManifestError::InvalidId(self.id.clone()));
        }
        if self.name.trim().is_empty() || self.version.trim().is_empty() {
            return Err(ManifestError::MissingText);
        }
        if let ExtensionKind::Source { width, height, fps } = self.kind {
            let side = 1..=MAX_SOURCE_SIDE;
            if !side.contains(&width)
                || !side.contains(&height)
                || !(1..=MAX_SOURCE_FPS).contains(&fps)
            {
                return Err(ManifestError::InvalidSource);
            }
        }
        let mut keys = HashSet::new();
        for property in &self.properties {
            if property.key.is_empty()
                || !keys.insert(&property.key)
                || !property.control.is_valid()
            {
                return Err(ManifestError::InvalidProperty(property.key.clone()));
            }
        }
        Ok(())
    }

    /// The value of every property in manifest order, as handed to the extension.
    pub fn values(&self, saved: &BTreeMap<String, f64>) -> Vec<f64> {
        self.properties
            .iter()
            .map(|p| {
                saved
                    .get(&p.key)
                    .map_or_else(|| p.control.default_value(), |v| p.control.clamp(*v))
            })
            .collect()
    }

    /// Every property at its default, as a new source or filter starts.
    pub fn defaults(&self) -> BTreeMap<String, f64> {
        self.properties
            .iter()
            .map(|p| (p.key.clone(), p.control.default_value()))
            .collect()
    }
}
