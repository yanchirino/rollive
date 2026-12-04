use std::time::Duration;

use crate::error::ExtError;
use crate::runtime::{ExtInstance, LoadedExtension};

/// The instance behind one source or filter, rebuilt when its extension is reinstalled and
/// dropped after a failure so the next call starts clean.
#[derive(Debug, Default)]
pub struct Runner {
    instance: Option<ExtInstance>,
    pub last: Option<Duration>,
}

impl Runner {
    pub fn run<T>(
        &mut self,
        extension: &LoadedExtension,
        call: impl FnOnce(&mut ExtInstance) -> Result<T, ExtError>,
    ) -> Option<T> {
        if self
            .instance
            .as_ref()
            .is_some_and(|i| !i.is_instance_of(extension))
        {
            self.instance = None;
        }
        let result = match self.instance.as_mut() {
            Some(instance) => call(instance),
            None => ExtInstance::new(extension).and_then(|mut instance| {
                let result = call(&mut instance);
                self.instance = Some(instance);
                result
            }),
        };
        result
            .inspect_err(|error| {
                tracing::warn!(id = %extension.manifest().id, %error, "extension failed");
                self.instance = None;
            })
            .ok()
    }
}
