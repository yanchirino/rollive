use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use rollive_media::Frame;
use wasmtime::{Memory, Store, TypedFunc};

use super::abi::{ALLOC_EXPORT, BYTES_PER_PIXEL, BYTES_PER_VALUE, MEMORY_EXPORT};
use super::loaded_extension::LoadedExtension;
use super::sandbox::{FUEL_BASE, FUEL_PER_PIXEL, SandboxState, sandbox_linker, sandbox_store};
use crate::error::ExtError;
use crate::spec::{ExtensionKind, Manifest};

/// `(buffer, width, height, time_ms)`.
type Entry = TypedFunc<(i32, i32, i32, i64), ()>;

/// One running copy of an extension, owned by a single source or filter so its state (an
/// animation, a history) belongs to that one use.
pub struct ExtInstance {
    manifest: Arc<Manifest>,
    store: Store<SandboxState>,
    memory: Memory,
    alloc: TypedFunc<i32, i32>,
    entry: Entry,
}

impl std::fmt::Debug for ExtInstance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExtInstance")
            .field("id", &self.manifest.id)
            .finish_non_exhaustive()
    }
}

impl ExtInstance {
    pub fn new(extension: &LoadedExtension) -> Result<Self, ExtError> {
        let module = extension.module();
        let manifest = Arc::clone(extension.shared_manifest());
        let mut store = sandbox_store(module.engine(), &manifest.id, ());
        store.set_fuel(FUEL_BASE)?;
        let instance = sandbox_linker(module.engine())?.instantiate(&mut store, module)?;
        let memory = instance
            .get_memory(&mut store, MEMORY_EXPORT)
            .ok_or(ExtError::MissingExport(MEMORY_EXPORT))?;
        let alloc = instance
            .get_typed_func(&mut store, ALLOC_EXPORT)
            .map_err(|_| ExtError::MissingExport(ALLOC_EXPORT))?;
        let name = LoadedExtension::entry_point(manifest.kind);
        let entry = instance
            .get_typed_func(&mut store, name)
            .map_err(|_| ExtError::MissingExport(name))?;
        Ok(Self {
            manifest,
            store,
            memory,
            alloc,
            entry,
        })
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub fn is_instance_of(&self, extension: &LoadedExtension) -> bool {
        Arc::ptr_eq(&self.manifest, extension.shared_manifest())
    }

    /// The source's next picture at the size its manifest declares.
    pub fn render(
        &mut self,
        properties: &BTreeMap<String, f64>,
        now: Duration,
    ) -> Result<Frame, ExtError> {
        let ExtensionKind::Source { width, height, .. } = self.manifest.kind else {
            return Err(ExtError::WrongKind);
        };
        let values = self.manifest.values(properties);
        let rgba = self.run(&values, width, height, None, now)?;
        Ok(Frame {
            width,
            height,
            rgba,
        })
    }

    /// `frame` transformed in place by the filter; the size never changes.
    pub fn filter(
        &mut self,
        properties: &BTreeMap<String, f64>,
        frame: &Frame,
        now: Duration,
    ) -> Result<Frame, ExtError> {
        if self.manifest.kind != ExtensionKind::Filter {
            return Err(ExtError::WrongKind);
        }
        let values = self.manifest.values(properties);
        let rgba = self.run(&values, frame.width, frame.height, Some(&frame.rgba), now)?;
        Ok(Frame {
            width: frame.width,
            height: frame.height,
            rgba,
        })
    }

    fn run(
        &mut self,
        values: &[f64],
        width: u32,
        height: u32,
        input: Option<&[u8]>,
        now: Duration,
    ) -> Result<Vec<u8>, ExtError> {
        let pixels = u64::from(width) * u64::from(height);
        let pixel_bytes = usize::try_from(pixels)
            .ok()
            .and_then(|p| p.checked_mul(BYTES_PER_PIXEL))
            .ok_or(ExtError::OutOfBounds)?;
        if input.is_some_and(|rgba| rgba.len() != pixel_bytes) {
            return Err(ExtError::OutOfBounds);
        }
        let head = values.len() * BYTES_PER_VALUE;
        let total = i32::try_from(head + pixel_bytes).map_err(|_| ExtError::OutOfBounds)?;
        let side = |v: u32| i32::try_from(v).map_err(|_| ExtError::OutOfBounds);
        let (w, h) = (side(width)?, side(height)?);
        self.store
            .set_fuel(FUEL_BASE.saturating_add(FUEL_PER_PIXEL.saturating_mul(pixels)))?;
        let ptr = self.alloc.call(&mut self.store, total)?;
        let start = usize::try_from(ptr).map_err(|_| ExtError::OutOfBounds)?;
        let encoded: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.memory
            .write(&mut self.store, start, &encoded)
            .map_err(|_| ExtError::OutOfBounds)?;
        if let Some(rgba) = input {
            self.memory
                .write(&mut self.store, start + head, rgba)
                .map_err(|_| ExtError::OutOfBounds)?;
        }
        let ms = i64::try_from(now.as_millis()).unwrap_or(i64::MAX);
        self.entry.call(&mut self.store, (ptr, w, h, ms))?;
        let mut out = vec![0; pixel_bytes];
        self.memory
            .read(&self.store, start + head, &mut out)
            .map_err(|_| ExtError::OutOfBounds)?;
        Ok(out)
    }
}
