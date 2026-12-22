//! Tests to check if wasmi's fuel metering works as intended.

use wasmi::{Config, Engine, Error, FuelCosts, Func, Linker, Module, Store};

/// Setup [`Engine`] and [`Store`] for fuel metering.
fn test_setup() -> (Store<()>, Linker<()>) {
    let mut config = Config::default();
    config.consume_fuel(true);
    config.compilation_mode(wasmi::CompilationMode::Eager);
    let engine = Engine::new(&config);
    let store = Store::new(&engine, ());
    let linker = Linker::new(&engine);
    (store, linker)
}

/// Compiles the `wasm` encoded bytes into a [`Module`].
///
/// # Panics
///
/// If an error occurred upon module compilation, validation or translation.
fn create_module(store: &Store<()>, bytes: &[u8]) -> Module {
    Module::new(store.engine(), bytes).unwrap()
}

/// Setup [`Store`] and [`Instance`] for fuel metering.
fn default_test_setup(wasm: &[u8]) -> (Store<()>, Func) {
    let (mut store, linker) = test_setup();
    let module = create_module(&store, wasm);
    let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
    let func = instance.get_func(&store, "test").unwrap();
    (store, func)
}

/// Asserts that the call was successful.
///
/// # Note
///
/// We just check if the call succeeded, not if the results are correct.
/// That is to be determined by another kind of test.
#[track_caller]
fn assert_success(call_result: Result<i32, Error>) {
    assert!(call_result.is_ok());
    assert_eq!(call_result.unwrap(), -1);
}

/// The test module exporting a function as `"test"`.
///
/// # Note
///
/// The module's `memory` has one pages minimum and one page maximum
/// and thus cannot grow. Therefore the `memory.grow` operation in
/// the `test` function will fail and only consume a small amount of
/// fuel in lazy mode but will still consume a large amount in eager
/// mode.
fn test_module() -> &'static str {
    r#"
    (module
        (memory 1 1)
        (func (export "test") (result i32)
            (memory.grow (i32.const 1))
        )
    )"#
}

fn check_fuel_consumption(given_fuel: u64, consumed_fuel: u64) {
    assert!(given_fuel >= consumed_fuel);
    let wasm = test_module();
    let (mut store, func) = default_test_setup(wasm.as_bytes());
    let func = func.typed::<(), i32>(&store).unwrap();
    // Now add enough fuel, so execution should succeed.
    store.set_fuel(given_fuel).unwrap(); // this is just enough fuel for a successful `memory.grow`
    assert_success(func.call(&mut store, ()));
    assert_eq!(given_fuel - store.get_fuel().unwrap(), consumed_fuel);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn fuel_consumption_01() {
    check_fuel_consumption(5, 3);
}

/// A method of [`FuelCosts`].
#[derive(Copy, Clone, PartialEq, Eq)]
enum Method {
    MemoryGrow,
    MemoryCopy,
    MemoryFill,
    MemoryInit,
    TableGrow,
    TableCopy,
    TableFill,
    TableInit,
    TranslateFunc,
    ValidateFunc,
    ZeroLocals,
}

/// Charges `len` fuel for the `charged` [`Method`] and nothing for all others.
struct ChargeLen {
    charged: Option<Method>,
}

impl ChargeLen {
    /// Returns the fuel charged by `method` for `len`.
    fn charge(&self, method: Method, len: usize) -> u64 {
        match self.charged == Some(method) {
            true => len as u64,
            false => 0,
        }
    }
}

impl FuelCosts for ChargeLen {
    fn memory_grow(&self, len: usize) -> u64 {
        self.charge(Method::MemoryGrow, len)
    }

    fn memory_copy(&self, len: usize) -> u64 {
        self.charge(Method::MemoryCopy, len)
    }

    fn memory_fill(&self, len: usize) -> u64 {
        self.charge(Method::MemoryFill, len)
    }

    fn memory_init(&self, len: usize) -> u64 {
        self.charge(Method::MemoryInit, len)
    }

    fn table_grow(&self, len: usize) -> u64 {
        self.charge(Method::TableGrow, len)
    }

    fn table_copy(&self, len: usize) -> u64 {
        self.charge(Method::TableCopy, len)
    }

    fn table_fill(&self, len: usize) -> u64 {
        self.charge(Method::TableFill, len)
    }

    fn table_init(&self, len: usize) -> u64 {
        self.charge(Method::TableInit, len)
    }

    fn translate_func(&self, len: usize) -> u64 {
        self.charge(Method::TranslateFunc, len)
    }

    fn validate_func(&self, len: usize) -> u64 {
        self.charge(Method::ValidateFunc, len)
    }

    fn zero_locals(&self, len: usize) -> u64 {
        self.charge(Method::ZeroLocals, len)
    }
}

/// Returns the fuel consumed by lazily compiling and calling the `"test"` function of `wasm` using `costs`.
fn consumed_fuel_with(costs: impl FuelCosts + Send + Sync + 'static, wasm: &str) -> u64 {
    let mut config = Config::default();
    config
        .consume_fuel(true)
        .compilation_mode(wasmi::CompilationMode::Lazy)
        .fuel_cost(costs);
    let engine = Engine::new(&config);
    let mut store = Store::new(&engine, ());
    let module = Module::new(&engine, wasm).unwrap();
    let instance = Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let func = instance.get_typed_func::<(), ()>(&store, "test").unwrap();
    let given_fuel = 1_000_000;
    store.set_fuel(given_fuel).unwrap();
    func.call(&mut store, ()).unwrap();
    given_fuel - store.get_fuel().unwrap()
}

/// Asserts that calling the `"test"` function of `wasm` charges `method` exactly once for `len`.
fn assert_charged(method: Method, len: u64, wasm: &str) {
    let charged = consumed_fuel_with(
        ChargeLen {
            charged: Some(method),
        },
        wasm,
    );
    let uncharged = consumed_fuel_with(ChargeLen { charged: None }, wasm);
    assert_eq!(charged - uncharged, len);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn memory_grow_cost_is_charged() {
    let wasm = r#"
        (module
            (memory 0)
            (func (export "test")
                (drop (memory.grow (i32.const 1)))
            )
        )
    "#;
    assert_charged(Method::MemoryGrow, 65536, wasm);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn memory_copy_cost_is_charged() {
    let wasm = r#"
        (module
            (memory 1)
            (func (export "test")
                (memory.copy (i32.const 0) (i32.const 100) (i32.const 100))
            )
        )
    "#;
    assert_charged(Method::MemoryCopy, 100, wasm);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn memory_fill_cost_is_charged() {
    let wasm = r#"
        (module
            (memory 1)
            (func (export "test")
                (memory.fill (i32.const 0) (i32.const 0) (i32.const 100))
            )
        )
    "#;
    assert_charged(Method::MemoryFill, 100, wasm);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn memory_init_cost_is_charged() {
    let wasm = r#"
        (module
            (memory 1)
            (data "abcd")
            (func (export "test")
                (memory.init 0 (i32.const 0) (i32.const 0) (i32.const 4))
            )
        )
    "#;
    assert_charged(Method::MemoryInit, 4, wasm);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn table_grow_cost_is_charged() {
    let wasm = r#"
        (module
            (table 0 funcref)
            (func (export "test")
                (drop (table.grow (ref.null func) (i32.const 3)))
            )
        )
    "#;
    assert_charged(Method::TableGrow, 3, wasm);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn table_copy_cost_is_charged() {
    let wasm = r#"
        (module
            (table 4 funcref)
            (func (export "test")
                (table.copy (i32.const 0) (i32.const 1) (i32.const 3))
            )
        )
    "#;
    assert_charged(Method::TableCopy, 3, wasm);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn table_fill_cost_is_charged() {
    let wasm = r#"
        (module
            (table 3 funcref)
            (func (export "test")
                (table.fill (i32.const 0) (ref.null func) (i32.const 3))
            )
        )
    "#;
    assert_charged(Method::TableFill, 3, wasm);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn table_init_cost_is_charged() {
    let wasm = r#"
        (module
            (table 3 funcref)
            (elem func $f $f $f)
            (func $f)
            (func (export "test")
                (table.init 0 (i32.const 0) (i32.const 0) (i32.const 3))
            )
        )
    "#;
    assert_charged(Method::TableInit, 3, wasm);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn translate_func_cost_is_charged() {
    // The body of `"test"` is 2 bytes: its local declarations (`0x00`) and `end` (`0x0B`).
    let wasm = r#"(module (func (export "test")))"#;
    assert_charged(Method::TranslateFunc, 2, wasm);
}

#[test]
#[cfg_attr(not(all(feature = "wat", feature = "validate")), ignore)]
fn validate_func_cost_is_charged() {
    // The body of `"test"` is 2 bytes: its local declarations (`0x00`) and `end` (`0x0B`).
    let wasm = r#"(module (func (export "test")))"#;
    assert_charged(Method::ValidateFunc, 2, wasm);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn zero_locals_cost_is_charged() {
    let wasm = r#"
        (module
            (func (export "test")
                (local i64 i64 i64 i64 i64 i64 i64 i64 i64 i64 i64 i64 i64 i64 i64 i64)
            )
        )
    "#;
    assert_charged(Method::ZeroLocals, 16, wasm);
}
