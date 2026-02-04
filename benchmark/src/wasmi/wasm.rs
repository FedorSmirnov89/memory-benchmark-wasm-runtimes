use core::str;
use wasmi::{Memory, Func, AsContext, Caller, Config, Engine, Instance, Module, Store};

extern crate alloc;

pub(super) struct Runtime {
    pub(super) store: Store<()>,
    pub(super) module: Module,
}

pub fn init_runtime() -> Result<Runtime, &'static str> {
    let mut cfg = Config::default();
    cfg.compilation_mode(wasmi::CompilationMode::Eager);
    let engine = Engine::new(&cfg);

    static WASM: &[u8] = include_bytes!(
        "../../../benchmark_module/target/wasm32-unknown-unknown/release/benchmark_module.wasm"
    ); // the module we loaded
    let module =
        unsafe { Module::new_unchecked(&engine, WASM).map_err(|_e| "failed to load module")? };

    let state = ();
    let store = Store::new(&engine, state);

    Ok(Runtime {
        store,
        module,
    })
}

pub fn instantiate_module(
    mut store: Store<()>,
    module: Module,
) -> Result<(Store<()>, Instance), &'static str> {
    let log_func = Func::wrap(&mut store, log);
    let instance = Instance::new(&mut store, &module, &[log_func.into()])
        .expect("failed to instantiate module");
    Ok((store, instance))
}

pub(super) fn log(mut caller: Caller<'_, ()>, buffer_ptr: u32, length: u32) {
    let memory = get_memory(&mut caller);
    let store = caller.as_context();
    let data_start = buffer_ptr as usize;
    let data_end = data_start + (length as usize);
    let data = &memory.data(&store)[data_start..data_end];

    let Ok(msg) = str::from_utf8(data) else {
        defmt::error!("module logged using and invalid string");
        return;
    };

    defmt::info!("module msg: {}", msg);
}

fn get_memory<T>(caller: &mut Caller<'_, T>) -> Memory {
    caller
        .get_export("memory")
        .expect("module memory checked during module load")
        .into_memory()
        .expect("module memory checked during module load")
}
