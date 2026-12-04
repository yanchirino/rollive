use crate::runtime::LoadedExtension;

/// The enabled, installed extension with a manifest id, if any.
pub type Lookup<'a> = &'a dyn Fn(&str) -> Option<LoadedExtension>;
