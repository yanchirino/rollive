use wasmtime::{Caller, Config, Engine, Extern, Linker, Store, StoreLimits, StoreLimitsBuilder};

use super::abi::{HOST_MODULE, LOG_IMPORT, MEMORY_EXPORT};
use crate::error::ExtError;

/// Linear memory one extension instance may grow to.
pub(crate) const MEMORY_LIMIT: usize = 128 << 20;
/// Instructions every call may spend besides its per-pixel share.
pub(crate) const FUEL_BASE: u64 = 1_000_000;
pub(crate) const FUEL_PER_PIXEL: u64 = 256;

/// What an extension's store carries: its name for the log, its resource limits and whatever
/// extra imports its `host` serves.
#[derive(Debug)]
pub struct SandboxState<H = ()> {
    name: String,
    limits: StoreLimits,
    pub host: H,
}

/// An engine that meters instructions, so a stuck extension runs out of fuel instead of
/// stalling the render thread.
pub fn sandbox_engine() -> Result<Engine, ExtError> {
    let mut config = Config::new();
    config.consume_fuel(true);
    Ok(Engine::new(&config)?)
}

pub fn sandbox_store<H>(engine: &Engine, name: &str, host: H) -> Store<SandboxState<H>> {
    let limits = StoreLimitsBuilder::new()
        .memory_size(MEMORY_LIMIT)
        .instances(1)
        .build();
    let mut store = Store::new(
        engine,
        SandboxState {
            name: name.to_string(),
            limits,
            host,
        },
    );
    store.limiter(|state| &mut state.limits);
    store
}

/// `len` bytes at `ptr` in the guest's memory; `None` when the range falls outside it.
pub fn guest_bytes<T>(caller: &mut Caller<'_, T>, ptr: i32, len: i32) -> Option<Vec<u8>> {
    let Some(Extern::Memory(memory)) = caller.get_export(MEMORY_EXPORT) else {
        return None;
    };
    let start = usize::try_from(ptr).ok()?;
    let end = start.checked_add(usize::try_from(len).ok()?)?;
    memory.data(&caller).get(start..end).map(<[u8]>::to_vec)
}

/// The base import every extension gets is a log line: no files, network, clock or randomness.
pub fn sandbox_linker<H: 'static>(engine: &Engine) -> Result<Linker<SandboxState<H>>, ExtError> {
    let mut linker = Linker::new(engine);
    linker.func_wrap(
        HOST_MODULE,
        LOG_IMPORT,
        |mut caller: Caller<'_, SandboxState<H>>, ptr: i32, len: i32| {
            if let Some(bytes) = guest_bytes(&mut caller, ptr, len) {
                let text = String::from_utf8_lossy(&bytes);
                tracing::info!(extension = %caller.data().name, "{text}");
            }
        },
    )?;
    Ok(linker)
}
