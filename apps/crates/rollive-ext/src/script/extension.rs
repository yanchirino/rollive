use rollive_remote::Handler;
use wasmtime::{Caller, Engine, Memory, Module, Store, TypedFunc};

use super::ext_event::ExtEvent;
use crate::error::ExtError;
use crate::runtime::abi::{
    ALLOC_EXPORT, HOST_MODULE, MEMORY_EXPORT, ON_EVENT_EXPORT, REQUEST_IMPORT,
};
use crate::runtime::sandbox::{SandboxState, guest_bytes, sandbox_linker, sandbox_store};

/// Instructions per event, so a stuck script cannot freeze the studio.
const FUEL_PER_EVENT: u64 = 10_000_000;
const OK: i32 = 0;
const FAILED: i32 = 1;

/// One loaded script: exports `memory`, `alloc(len) -> ptr` and `on_event(ptr, len)`;
/// imports `rollive.log(ptr, len)` and `rollive.request(ptr, len) -> status`.
pub struct Extension {
    name: String,
    store: Store<SandboxState<Handler>>,
    memory: Memory,
    alloc: TypedFunc<i32, i32>,
    on_event: TypedFunc<(i32, i32), ()>,
}

impl std::fmt::Debug for Extension {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Extension")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl Extension {
    pub fn load(
        engine: &Engine,
        name: &str,
        wasm: &[u8],
        requester: Handler,
    ) -> Result<Self, ExtError> {
        let module = Module::new(engine, wasm)?;
        let mut linker = sandbox_linker::<Handler>(engine)?;
        linker.func_wrap(
            HOST_MODULE,
            REQUEST_IMPORT,
            |mut caller: Caller<'_, SandboxState<Handler>>, ptr: i32, len: i32| -> i32 {
                let action = guest_bytes(&mut caller, ptr, len)
                    .and_then(|json| serde_json::from_slice(&json).ok());
                match action {
                    Some(action) if (caller.data().host)(action).is_ok() => OK,
                    _ => FAILED,
                }
            },
        )?;
        let mut store = sandbox_store(engine, name, requester);
        store.set_fuel(FUEL_PER_EVENT)?;
        let instance = linker.instantiate(&mut store, &module)?;
        let memory = instance
            .get_memory(&mut store, MEMORY_EXPORT)
            .ok_or(ExtError::MissingExport(MEMORY_EXPORT))?;
        let alloc = instance
            .get_typed_func(&mut store, ALLOC_EXPORT)
            .map_err(|_| ExtError::MissingExport(ALLOC_EXPORT))?;
        let on_event = instance
            .get_typed_func(&mut store, ON_EVENT_EXPORT)
            .map_err(|_| ExtError::MissingExport(ON_EVENT_EXPORT))?;
        Ok(Self {
            name: name.to_string(),
            store,
            memory,
            alloc,
            on_event,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Hands `event` to the script; a trap or running out of fuel only affects this script.
    pub fn dispatch(&mut self, event: &ExtEvent) -> Result<(), ExtError> {
        let json = serde_json::to_vec(event).map_err(wasmtime::Error::new)?;
        self.store.set_fuel(FUEL_PER_EVENT)?;
        let len = i32::try_from(json.len()).map_err(wasmtime::Error::new)?;
        let ptr = self.alloc.call(&mut self.store, len)?;
        let start = usize::try_from(ptr).map_err(wasmtime::Error::new)?;
        self.memory
            .write(&mut self.store, start, &json)
            .map_err(wasmtime::Error::new)?;
        self.on_event.call(&mut self.store, (ptr, len))?;
        Ok(())
    }
}
