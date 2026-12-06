//! Running extension modules in wasmtime, inside the limits of the API.
//!
//! The engine is the extensions' own, apart from the grammars': only
//! extensions pay for counting fuel. Winch compiles, as for the grammars:
//! the first view opens fast and the work of a view is small.

use std::fs;
use std::sync::Arc;

use wasmtime::{
    Caller, Config, Engine, Extern, Linker, Memory, ResourceLimiter, Store, Strategy, Trap,
    TypedFunc,
};

use super::ExtensionError;
use super::answer::{self, ViewLine};
use super::manifest::Extension;
use super::source::Source;
use crate::byte_edits::ByteEdits;

/// The most lines one call may ask for, several screens' worth.
pub const MAX_LINES_PER_CALL: u32 = 1024;
/// The largest answer of one call.
const MAX_ANSWER_BYTES: usize = MAX_LINES_PER_CALL as usize * 4 * 1024;
/// The most table elements a module may have.
const MAX_TABLE_ELEMENTS: usize = 100_000;

const IMPORT_MODULE: &str = "strax";
const IMPORT_READ: &str = "read";
const EXPORT_MEMORY: &str = "memory";
const EXPORT_LINES: &str = "strax_view_lines";
const EXPORT_RENDER: &str = "strax_view_render";

/// What one extension may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Computing budget of one call, in wasmtime fuel: about one unit per
    /// WebAssembly instruction, plus one per byte `strax.read` reads.
    pub fuel: u64,
    /// The most linear memory, in bytes.
    pub memory: usize,
}

impl Default for Limits {
    /// A budget that stops an endless loop after a fraction of a second
    /// and memory for a few megabytes of buffers (docs/EXTENSIONS.md).
    fn default() -> Self {
        Self {
            fuel: 100_000_000,
            memory: 64 * 1024 * 1024,
        }
    }
}

/// The WebAssembly runtime of extensions. Creating it costs a few
/// milliseconds, so it is made when the first view opens.
pub struct Runtime {
    engine: Engine,
    linker: Linker<HostState>,
}

/// A compiled extension module; views of it start from here.
#[derive(Clone)]
pub struct Module {
    module: wasmtime::Module,
}

/// An open view: an instance of a module, bound to the bytes it shows.
/// Calls run on the thread that owns it, one at a time. After an error the
/// view should be dropped: the instance may be left half-way.
pub struct View {
    store: Store<HostState>,
    memory: Memory,
    lines: TypedFunc<(i32, i64), i64>,
    render: TypedFunc<(i32, i64, i64, i32), i64>,
    index: i32,
    limits: Limits,
    /// The answers carry a place per character (an editable view).
    places: bool,
}

/// What the host functions of a view see.
struct HostState {
    source: Source,
    limits: Limits,
    /// A request to grow memory past the limit was refused during the call.
    refused_memory: bool,
    /// A host function stopped the call.
    fault: Option<ExtensionError>,
}

impl Runtime {
    /// Sets up the engine and the one function extensions get.
    pub fn new() -> Result<Self, ExtensionError> {
        let mut config = Config::new();
        config.strategy(Strategy::Winch);
        config.consume_fuel(true);
        let engine = Engine::new(&config).map_err(runtime_error)?;
        let mut linker = Linker::new(&engine);
        linker
            .func_wrap(IMPORT_MODULE, IMPORT_READ, read)
            .map_err(runtime_error)?;
        Ok(Self { engine, linker })
    }

    /// Reads and compiles the module of `extension`.
    pub fn load(&self, extension: &Extension) -> Result<Module, ExtensionError> {
        let path = extension.module_path();
        let bytes = fs::read(&path).map_err(|error| ExtensionError::ModuleFile {
            path: path.clone(),
            message: error.to_string(),
        })?;
        self.compile(&bytes)
    }

    /// Compiles a module and checks it asks only for `strax.read`.
    pub fn compile(&self, bytes: &[u8]) -> Result<Module, ExtensionError> {
        let module = wasmtime::Module::new(&self.engine, bytes).map_err(module_error)?;
        if let Some(import) = module
            .imports()
            .find(|import| (import.module(), import.name()) != (IMPORT_MODULE, IMPORT_READ))
        {
            return Err(ExtensionError::Import {
                name: format!("{}.{}", import.module(), import.name()),
            });
        }
        Ok(Module { module })
    }

    /// Starts the view at position `index` of the extension's manifest
    /// on `source`.
    pub fn open(
        &self,
        module: &Module,
        index: usize,
        source: Source,
        limits: Limits,
    ) -> Result<View, ExtensionError> {
        let state = HostState {
            source,
            limits,
            refused_memory: false,
            fault: None,
        };
        let mut store = Store::new(&self.engine, state);
        store.limiter(|state| state);
        // A start function runs during instantiation, on the same budget.
        store.set_fuel(limits.fuel).map_err(runtime_error)?;
        let instance = self
            .linker
            .instantiate(&mut store, &module.module)
            .map_err(|error| stopped(&mut store, error).unwrap_or_else(module_error))?;
        let memory = instance
            .get_memory(&mut store, EXPORT_MEMORY)
            .ok_or_else(|| ExtensionError::Module {
                message: format!("it exports no memory named '{EXPORT_MEMORY}'"),
            })?;
        let lines = instance
            .get_typed_func(&mut store, EXPORT_LINES)
            .map_err(|error| export_error(EXPORT_LINES, "(i32, i64) -> i64", &error))?;
        let render = instance
            .get_typed_func(&mut store, EXPORT_RENDER)
            .map_err(|error| export_error(EXPORT_RENDER, "(i32, i64, i64, i32) -> i64", &error))?;
        let index = i32::try_from(index).map_err(|_| ExtensionError::Module {
            message: format!("it has no view {index}"),
        })?;
        Ok(View {
            store,
            memory,
            lines,
            render,
            index,
            limits,
            places: false,
        })
    }
}

impl View {
    /// The view is editable (its manifest names `bytes_per_line`): its
    /// answers carry a place for every character.
    pub fn with_byte_places(mut self) -> Self {
        self.places = true;
        self
    }

    /// Shows the bytes with `edits`, made on the bytes the view opened
    /// with; the line count may change, so ask for it again.
    pub fn set_edits(&mut self, edits: ByteEdits) {
        self.store.data_mut().source.set_edits(edits);
    }

    /// The bytes the view opened with, shared, if they are in memory
    /// rather than in a file.
    pub fn memory(&self) -> Option<Arc<[u8]>> {
        self.store.data().source.memory()
    }

    /// The length of the bytes the view shows.
    pub fn len(&self) -> u64 {
        self.store.data().source.len()
    }

    /// Whether the view shows no bytes.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// How many lines the view has.
    pub fn line_count(&mut self) -> Result<u64, ExtensionError> {
        self.prepare()?;
        let size = self.size();
        let count = self
            .lines
            .call(&mut self.store, (self.index, size))
            .map_err(|error| self.failed(error))?;
        u64::try_from(count).map_err(|_| ExtensionError::BrokenAnswer {
            reason: format!("{count} lines"),
        })
    }

    /// The lines from `first` on, at most `count` (and at most
    /// [`MAX_LINES_PER_CALL`]); fewer at the end of the view.
    pub fn lines(&mut self, first: u64, count: u32) -> Result<Vec<ViewLine>, ExtensionError> {
        let count = count.min(MAX_LINES_PER_CALL);
        let Ok(first) = i64::try_from(first) else {
            return Ok(Vec::new());
        };
        if count == 0 {
            return Ok(Vec::new());
        }
        self.prepare()?;
        let size = self.size();
        // `count` is at most MAX_LINES_PER_CALL, far below i32::MAX.
        let wanted = count as i32;
        let packed = self
            .render
            .call(&mut self.store, (self.index, size, first, wanted))
            .map_err(|error| self.failed(error))?;
        // The answer's address in the high half, its length in the low half.
        let packed = packed as u64;
        let pointer = (packed >> 32) as usize;
        let length = (packed & u64::from(u32::MAX)) as usize;
        if length > MAX_ANSWER_BYTES {
            return Err(ExtensionError::BrokenAnswer {
                reason: format!("an answer of {length} bytes"),
            });
        }
        let bytes = self
            .memory
            .data(&self.store)
            .get(pointer..pointer.saturating_add(length))
            .ok_or_else(|| ExtensionError::BrokenAnswer {
                reason: "an answer outside its memory".into(),
            })?;
        answer::decode(bytes, count, self.places)
    }

    fn size(&self) -> i64 {
        // A file cannot be longer than i64::MAX bytes.
        i64::try_from(self.len()).unwrap_or(i64::MAX)
    }

    /// A fresh budget for the next call.
    fn prepare(&mut self) -> Result<(), ExtensionError> {
        let state = self.store.data_mut();
        state.refused_memory = false;
        state.fault = None;
        self.store.set_fuel(self.limits.fuel).map_err(runtime_error)
    }

    fn failed(&mut self, error: wasmtime::Error) -> ExtensionError {
        stopped(&mut self.store, error).unwrap_or_else(|error| ExtensionError::Crashed {
            message: error.to_string(),
        })
    }
}

impl ResourceLimiter for HostState {
    fn memory_growing(
        &mut self,
        _current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        if desired > self.limits.memory {
            self.refused_memory = true;
            return Ok(false);
        }
        Ok(true)
    }

    fn table_growing(
        &mut self,
        _current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        Ok(desired <= MAX_TABLE_ELEMENTS)
    }

    fn instances(&self) -> usize {
        1
    }

    fn memories(&self) -> usize {
        1
    }

    fn tables(&self) -> usize {
        4
    }
}

/// `strax.read(offset: i64, pointer: i32, length: i32) -> i32`: copies up
/// to `length` bytes of the file from `offset` into the module's memory at
/// `pointer` and returns how many; 0 from the end of the file on. Each
/// byte costs one unit of fuel.
fn read(
    mut caller: Caller<'_, HostState>,
    offset: i64,
    pointer: i32,
    length: i32,
) -> wasmtime::Result<i32> {
    let (Ok(offset), Ok(length)) = (u64::try_from(offset), usize::try_from(length)) else {
        return fault(&mut caller, "strax.read with a negative offset or length");
    };
    let Some(memory) = caller
        .get_export(EXPORT_MEMORY)
        .and_then(Extern::into_memory)
    else {
        return fault(&mut caller, "strax.read without a memory to read into");
    };
    // Addresses in 32-bit WebAssembly are unsigned.
    let start = pointer as u32 as usize;
    let (data, state) = memory.data_and_store_mut(&mut caller);
    let Some(target) = data.get_mut(start..start.saturating_add(length)) else {
        return fault(&mut caller, "strax.read into memory it does not have");
    };
    let count = match state.source.read_at(offset, target) {
        Ok(count) => count,
        Err(error) => {
            state.fault = Some(ExtensionError::Source {
                message: error.to_string(),
            });
            return Err(wasmtime::Error::msg("the file could not be read"));
        }
    };
    let fuel = caller.get_fuel()?;
    caller.set_fuel(fuel.saturating_sub(count as u64))?;
    // At most `length`, which came as an i32.
    Ok(count as i32)
}

/// Stops the call because the module misused a host function.
fn fault(caller: &mut Caller<'_, HostState>, message: &str) -> wasmtime::Result<i32> {
    caller.data_mut().fault = Some(ExtensionError::Crashed {
        message: message.into(),
    });
    Err(wasmtime::Error::msg(message.to_owned()))
}

/// The error for a call that stopped because of a limit, a host function
/// or a trap; any other error is handed back.
fn stopped(
    store: &mut Store<HostState>,
    error: wasmtime::Error,
) -> Result<ExtensionError, wasmtime::Error> {
    let state = store.data_mut();
    if let Some(fault) = state.fault.take() {
        return Ok(fault);
    }
    if state.refused_memory {
        return Ok(ExtensionError::OutOfMemory {
            limit: state.limits.memory,
        });
    }
    match error.downcast_ref::<Trap>() {
        Some(Trap::OutOfFuel) => Ok(ExtensionError::OutOfFuel {
            fuel: state.limits.fuel,
        }),
        Some(trap) => Ok(ExtensionError::Crashed {
            message: trap.to_string(),
        }),
        None => Err(error),
    }
}

fn runtime_error(error: wasmtime::Error) -> ExtensionError {
    ExtensionError::Runtime {
        message: error.to_string(),
    }
}

fn module_error(error: wasmtime::Error) -> ExtensionError {
    ExtensionError::Module {
        message: format!("{error:#}"),
    }
}

fn export_error(name: &str, signature: &str, error: &wasmtime::Error) -> ExtensionError {
    ExtensionError::Module {
        message: format!("it must export '{name}' as {signature} ({error})"),
    }
}
