use std::sync::Arc;

use wasmtime::{Engine, Module};

use super::abi::{FILTER_EXPORT, MANIFEST_EXPORT, MEMORY_EXPORT, RENDER_EXPORT};
use super::sandbox::{FUEL_BASE, sandbox_linker, sandbox_store};
use crate::error::ExtError;
use crate::spec::{ExtensionKind, Manifest};

/// A compiled, validated extension; cheap to clone and to instantiate per source or filter.
#[derive(Debug, Clone)]
pub struct LoadedExtension {
    manifest: Arc<Manifest>,
    module: Module,
}

impl LoadedExtension {
    /// Compiles `bytes` (binary or text format) and reads and checks its manifest.
    pub fn compile(engine: &Engine, bytes: &[u8]) -> Result<Self, ExtError> {
        let module = Module::new(engine, bytes)?;
        let mut store = sandbox_store(engine, MANIFEST_EXPORT, ());
        store.set_fuel(FUEL_BASE)?;
        let instance = sandbox_linker::<()>(engine)?.instantiate(&mut store, &module)?;
        let memory = instance
            .get_memory(&mut store, MEMORY_EXPORT)
            .ok_or(ExtError::MissingExport(MEMORY_EXPORT))?;
        let packed = instance
            .get_typed_func::<(), i64>(&mut store, MANIFEST_EXPORT)
            .map_err(|_| ExtError::MissingExport(MANIFEST_EXPORT))?
            .call(&mut store, ())?;
        let packed = u64::from_ne_bytes(packed.to_ne_bytes());
        let start = usize::try_from(packed >> 32).map_err(|_| ExtError::OutOfBounds)?;
        let len =
            usize::try_from(packed & u64::from(u32::MAX)).map_err(|_| ExtError::OutOfBounds)?;
        let json = start
            .checked_add(len)
            .and_then(|end| memory.data(&store).get(start..end))
            .ok_or(ExtError::OutOfBounds)?;
        let manifest = Manifest::parse(json)?;
        let entry = Self::entry_point(manifest.kind);
        if module
            .get_export(entry)
            .and_then(|e| e.func().cloned())
            .is_none()
        {
            return Err(ExtError::MissingExport(entry));
        }
        Ok(Self {
            manifest: Arc::new(manifest),
            module,
        })
    }

    /// The export each frame goes through for an extension of `kind`.
    pub fn entry_point(kind: ExtensionKind) -> &'static str {
        match kind {
            ExtensionKind::Source { .. } => RENDER_EXPORT,
            ExtensionKind::Filter => FILTER_EXPORT,
        }
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub(crate) fn shared_manifest(&self) -> &Arc<Manifest> {
        &self.manifest
    }

    pub(crate) fn module(&self) -> &Module {
        &self.module
    }
}
