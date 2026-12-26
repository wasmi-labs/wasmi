//! Tests to check if wasmi's ResourceLimiter works as intended.
use wasmi::{
    Config,
    Engine,
    Error,
    Linker,
    Memory,
    MemoryType,
    Module,
    Ref,
    RefType,
    ResourceLimiter,
    Store,
    StoreLimits,
    StoreLimitsBuilder,
    Table,
    TableType,
    TrapCode,
    TypedFunc,
    errors::{ErrorKind, InstantiationError, LimiterError, MemoryError, TableError},
};

/// Setup [`Engine`] and [`Store`] for resource limiting.
fn test_setup(limits: StoreLimits) -> (Store<StoreLimits>, Linker<StoreLimits>) {
    let config = Config::default();
    let engine = Engine::new(&config);
    let mut store = Store::new(&engine, limits);
    store.limiter(|limits| limits);
    let linker = Linker::new(&engine);
    (store, linker)
}

/// Compiles the `wasm` encoded bytes into a [`Module`].
///
/// # Panics
///
/// If an error occurred upon module compilation, validation or translation.
fn create_module(store: &Store<StoreLimits>, bytes: &[u8]) -> Result<Module, Error> {
    Module::new(store.engine(), bytes)
}

struct Test {
    store: Store<StoreLimits>,
    memory_grow: TypedFunc<i32, i32>,
    memory_size: TypedFunc<(), i32>,
    table_grow: TypedFunc<i32, i32>,
    table_size: TypedFunc<(), i32>,
}

impl Test {
    fn new(mem_pages: i32, table_elts: i32, limits: StoreLimits) -> Result<Self, Error> {
        let wasm = format!(
            r#"
            (module
                (memory {mem_pages})
                (table {table_elts} funcref)
                (func (export "memory_grow") (param $pages i32) (result i32) (memory.grow (local.get $pages)))
                (func (export "memory_size") (result i32) (memory.size))
                (func (export "table_grow") (param $elts i32) (result i32) (table.grow (ref.func 0) (local.get $elts)))
                (func (export "table_size") (result i32) (table.size))
            )
            "#
        );
        let (mut store, linker) = test_setup(limits);
        let module = create_module(&store, wasm.as_bytes())?;
        let instance = linker.instantiate_and_start(&mut store, &module)?;
        let memory_grow = instance.get_func(&store, "memory_grow").unwrap();
        let memory_size = instance.get_func(&store, "memory_size").unwrap();
        let table_grow = instance.get_func(&store, "table_grow").unwrap();
        let table_size = instance.get_func(&store, "table_size").unwrap();
        let memory_grow = memory_grow.typed::<i32, i32>(&store)?;
        let memory_size = memory_size.typed::<(), i32>(&store)?;
        let table_grow = table_grow.typed::<i32, i32>(&store)?;
        let table_size = table_size.typed::<(), i32>(&store)?;
        Ok(Self {
            store,
            memory_grow,
            memory_size,
            table_grow,
            table_size,
        })
    }
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_big_memory_fails_to_instantiate() {
    let loose_limits = StoreLimitsBuilder::new().memory_size(3 * (1 << 16)).build();
    let tight_limits = StoreLimitsBuilder::new().memory_size(2 * (1 << 16)).build();
    assert!(Test::new(3, 0, loose_limits).is_ok());
    assert!(Test::new(3, 0, tight_limits).is_err());
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_big_table_fails_to_instantiate() {
    let loose_limits = StoreLimitsBuilder::new().table_elements(100).build();
    let tight_limits = StoreLimitsBuilder::new().table_elements(99).build();
    assert!(Test::new(0, 100, loose_limits).is_ok());
    assert!(Test::new(0, 100, tight_limits).is_err());
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_memory_count_limit() {
    let limits = StoreLimitsBuilder::new().memories(0).build();
    assert!(Test::new(0, 0, limits).is_err());
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_instance_count_limit() {
    let limits = StoreLimitsBuilder::new().instances(0).build();
    assert!(Test::new(0, 0, limits).is_err());
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_tables_count_limit() {
    let limits = StoreLimitsBuilder::new().tables(0).build();
    assert!(Test::new(0, 0, limits).is_err());
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_memory_does_not_grow_on_limited_growth() -> Result<(), Error> {
    let limits = StoreLimitsBuilder::new().memory_size(3 * (1 << 16)).build();
    let mut test = Test::new(2, 0, limits)?;
    // By default the policy of a memory.grow failure is just for the instruction
    // to return -1 and not-grow the underlying memory. We also have the option to
    // trap on failure, which is exercised by the next test below.

    // Check memory size is what we expect.
    assert_eq!(test.memory_size.call(&mut test.store, ())?, 2);
    // First memory.grow doesn't hit the limit, so succeeds, returns previous size.
    assert_eq!(test.memory_grow.call(&mut test.store, 1)?, 2);
    // Check memory size is what we expect.
    assert_eq!(test.memory_size.call(&mut test.store, ())?, 3);
    // Second call goes past the limit, so fails to grow the memory, but returns Ok(-1)
    assert_eq!(test.memory_grow.call(&mut test.store, 1)?, -1);
    // Check memory size is what we expect.
    assert_eq!(test.memory_size.call(&mut test.store, ())?, 3);
    Ok(())
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_memory_traps_on_limited_growth() -> Result<(), Error> {
    let limits = StoreLimitsBuilder::new()
        .memory_size(3 * (1 << 16))
        .trap_on_grow_failure(true)
        .build();
    let mut test = Test::new(2, 0, limits)?;
    // Check memory size is what we expect.
    assert_eq!(test.memory_size.call(&mut test.store, ())?, 2);
    // First memory.grow doesn't hit the limit, so succeeds, returns previous size.
    assert_eq!(test.memory_grow.call(&mut test.store, 1)?, 2);
    // Check memory size is what we expect.
    assert_eq!(test.memory_size.call(&mut test.store, ())?, 3);
    // Second call goes past the limit, so fails to grow the memory, and we've configured it to trap.
    assert!(matches!(
        test.memory_grow
            .call(&mut test.store, 1)
            .unwrap_err()
            .as_trap_code(),
        Some(TrapCode::GrowthOperationLimited)
    ));
    // Check memory size is what we expect.
    assert_eq!(test.memory_size.call(&mut test.store, ())?, 0x3);
    Ok(())
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_table_does_not_grow_on_limited_growth() -> Result<(), Error> {
    let limits = StoreLimitsBuilder::new().table_elements(100).build();
    let mut test = Test::new(0, 99, limits)?;
    // By default the policy of a table.grow failure is just for the instruction
    // to return -1 and not-grow the underlying table. We also have the option to
    // trap on failure, which is exercised by the next test below.

    // Check table size is what we expect.
    assert_eq!(test.table_size.call(&mut test.store, ())?, 99);
    // First table.grow doesn't hit the limit, so succeeds, returns previous size.
    assert_eq!(test.table_grow.call(&mut test.store, 1)?, 99);
    // Check table size is what we expect.
    assert_eq!(test.table_size.call(&mut test.store, ())?, 100);
    // Second call goes past the limit, so fails to grow the table, but returns Ok(-1)
    assert_eq!(test.table_grow.call(&mut test.store, 1)?, -1);
    // Check table size is what we expect.
    assert_eq!(test.table_size.call(&mut test.store, ())?, 100);
    Ok(())
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_table_traps_on_limited_growth() -> Result<(), Error> {
    let limits = StoreLimitsBuilder::new()
        .table_elements(100)
        .trap_on_grow_failure(true)
        .build();
    let mut test = Test::new(0, 99, limits)?;
    // Check table size is what we expect.
    assert_eq!(test.table_size.call(&mut test.store, ())?, 99);
    // First table.grow doesn't hit the limit, so succeeds, returns previous size.
    assert_eq!(test.table_grow.call(&mut test.store, 1)?, 99);
    // Check table size is what we expect.
    assert_eq!(test.table_size.call(&mut test.store, ())?, 100);
    // Second call goes past the limit, so fails to grow the table, and we've configured it to trap.
    assert!(matches!(
        test.table_grow
            .call(&mut test.store, 1)
            .unwrap_err()
            .as_trap_code(),
        Some(TrapCode::GrowthOperationLimited)
    ));
    // Check table size is what we expect.
    assert_eq!(test.table_size.call(&mut test.store, ())?, 100);
    Ok(())
}

#[test]
fn test_host_memory_count_limit() -> Result<(), Error> {
    let limits = StoreLimitsBuilder::new().memories(1).build();
    let (mut store, _linker) = test_setup(limits);
    let ty = MemoryType::new(1, None)?;
    Memory::new(&mut store, ty)?;
    assert!(Memory::new(&mut store, ty).is_err());
    Ok(())
}

#[test]
fn test_host_static_memory_count_limit() -> Result<(), Error> {
    let limits = StoreLimitsBuilder::new().memories(1).build();
    let (mut store, _linker) = test_setup(limits);
    // Zero-sized static memories need no buffer.
    let ty = MemoryType::new(0, None)?;
    Memory::new_static(&mut store, ty, &mut [])?;
    assert!(Memory::new_static(&mut store, ty, &mut []).is_err());
    Ok(())
}

#[test]
fn test_host_table_count_limit() -> Result<(), Error> {
    let limits = StoreLimitsBuilder::new().tables(1).build();
    let (mut store, _linker) = test_setup(limits);
    let ty = TableType::new(RefType::Func, 1, None)?;
    Table::new(&mut store, ty, Ref::null(RefType::Func))?;
    assert!(Table::new(&mut store, ty, Ref::null(RefType::Func)).is_err());
    Ok(())
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_imported_memory_count_limit() -> Result<(), Error> {
    let limits = StoreLimitsBuilder::new().memories(1).build();
    let (mut store, mut linker) = test_setup(limits);
    let memory = Memory::new(&mut store, MemoryType::new(1, None)?)?;
    linker.define("env", "memory", memory)?;
    let imports = create_module(&store, br#"(module (import "env" "memory" (memory 1)))"#)?;
    let defines = create_module(
        &store,
        br#"(module (import "env" "memory" (memory 1)) (memory 1))"#,
    )?;
    linker.instantiate_and_start(&mut store, &imports)?;
    let error = linker
        .instantiate_and_start(&mut store, &defines)
        .unwrap_err();
    assert!(matches!(
        error.kind(),
        ErrorKind::Instantiation(InstantiationError::TooManyMemories)
    ));
    Ok(())
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_imported_table_count_limit() -> Result<(), Error> {
    let limits = StoreLimitsBuilder::new().tables(1).build();
    let (mut store, mut linker) = test_setup(limits);
    let ty = TableType::new(RefType::Func, 1, None)?;
    let table = Table::new(&mut store, ty, Ref::null(RefType::Func))?;
    linker.define("env", "table", table)?;
    let imports = create_module(
        &store,
        br#"(module (import "env" "table" (table 1 funcref)))"#,
    )?;
    let defines = create_module(
        &store,
        br#"(module (import "env" "table" (table 1 funcref)) (table 1 funcref))"#,
    )?;
    linker.instantiate_and_start(&mut store, &imports)?;
    let error = linker
        .instantiate_and_start(&mut store, &defines)
        .unwrap_err();
    assert!(matches!(
        error.kind(),
        ErrorKind::Instantiation(InstantiationError::TooManyTables)
    ));
    Ok(())
}

/// `trap_on_grow_failure` also traps on `memory.grow` past the declared maximum, as for tables.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_memory_traps_on_growth_past_declared_maximum() -> Result<(), Error> {
    let limits = StoreLimitsBuilder::new().trap_on_grow_failure(true).build();
    let (mut store, linker) = test_setup(limits);
    let module = create_module(
        &store,
        br#"(module (memory 1 1) (func (export "grow") (result i32) (memory.grow (i32.const 1))))"#,
    )?;
    let instance = linker.instantiate_and_start(&mut store, &module)?;
    let grow = instance.get_typed_func::<(), i32>(&store, "grow")?;
    assert!(matches!(
        grow.call(&mut store, ()).unwrap_err().as_trap_code(),
        Some(TrapCode::GrowthOperationLimited)
    ));
    Ok(())
}

/// `trap_on_grow_failure` also traps on `memory.grow` past the index type's maximum.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_memory_traps_on_growth_past_index_type_maximum() -> Result<(), Error> {
    let limits = StoreLimitsBuilder::new().trap_on_grow_failure(true).build();
    let mut test = Test::new(1, 0, limits)?;
    assert!(matches!(
        test.memory_grow
            .call(&mut test.store, -1)
            .unwrap_err()
            .as_trap_code(),
        Some(TrapCode::GrowthOperationLimited)
    ));
    Ok(())
}

/// `trap_on_grow_failure` also traps on `table.grow` past the index type's maximum.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn test_table_traps_on_growth_past_index_type_maximum() -> Result<(), Error> {
    let limits = StoreLimitsBuilder::new().trap_on_grow_failure(true).build();
    let mut test = Test::new(0, 1, limits)?;
    assert!(matches!(
        test.table_grow
            .call(&mut test.store, -1)
            .unwrap_err()
            .as_trap_code(),
        Some(TrapCode::GrowthOperationLimited)
    ));
    Ok(())
}

/// Records `(current, desired, maximum)` of every growth request and allows them iff `allow`.
#[derive(Default)]
struct GrowRecorder {
    requests: Vec<(usize, usize, Option<usize>)>,
    allow: bool,
    memory_grow_failures: usize,
    table_grow_failures: usize,
}

impl ResourceLimiter for GrowRecorder {
    fn memory_growing(
        &mut self,
        current: usize,
        desired: usize,
        maximum: Option<usize>,
    ) -> Result<bool, LimiterError> {
        self.requests.push((current, desired, maximum));
        Ok(self.allow)
    }

    fn memory_grow_failed(&mut self, _error: MemoryError) -> Result<(), LimiterError> {
        self.memory_grow_failures += 1;
        Ok(())
    }

    fn table_growing(
        &mut self,
        current: usize,
        desired: usize,
        maximum: Option<usize>,
    ) -> Result<bool, LimiterError> {
        self.requests.push((current, desired, maximum));
        Ok(self.allow)
    }

    fn table_grow_failed(&mut self, _error: TableError) -> Result<(), LimiterError> {
        self.table_grow_failures += 1;
        Ok(())
    }
}

/// Instantiates `wasm` with a [`GrowRecorder`] and returns its `grow` export.
fn grow_recorder_setup(wasm: &str) -> Result<(Store<GrowRecorder>, TypedFunc<(), i32>), Error> {
    let mut config = Config::default();
    config.wasm_custom_page_sizes(true);
    let engine = Engine::new(&config);
    let mut store = Store::new(
        &engine,
        GrowRecorder {
            allow: true,
            ..GrowRecorder::default()
        },
    );
    store.limiter(|recorder| recorder);
    let module = Module::new(&engine, wasm)?;
    let instance = Linker::new(&engine).instantiate_and_start(&mut store, &module)?;
    let grow = instance.get_typed_func::<(), i32>(&store, "grow")?;
    // Instantiation itself consults the limiter; ignore those requests.
    store.data_mut().requests.clear();
    Ok((store, grow))
}

/// `memory.grow` by a constant 0 must reach the limiter, which may also deny it.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn memory_grow_by_zero_notifies_limiter() -> Result<(), Error> {
    let (mut store, grow) = grow_recorder_setup(
        r#"(module (memory 1 2) (func (export "grow") (result i32) (memory.grow (i32.const 0))))"#,
    )?;
    let request = (1 << 16, 1 << 16, Some(2 << 16));
    assert_eq!(grow.call(&mut store, ())?, 1);
    assert_eq!(store.data().requests, [request]);
    store.data_mut().allow = false;
    assert_eq!(grow.call(&mut store, ())?, -1);
    assert_eq!(store.data().requests, [request, request]);
    Ok(())
}

/// `table.grow` by a constant 0 must reach the limiter, which may also deny it.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn table_grow_by_zero_notifies_limiter() -> Result<(), Error> {
    let (mut store, grow) = grow_recorder_setup(
        r#"(module (table 1 2 funcref) (func (export "grow") (result i32) (table.grow (ref.null func) (i32.const 0))))"#,
    )?;
    let request = (1, 1, Some(2));
    assert_eq!(grow.call(&mut store, ())?, 1);
    assert_eq!(store.data().requests, [request]);
    store.data_mut().allow = false;
    assert_eq!(grow.call(&mut store, ())?, -1);
    assert_eq!(store.data().requests, [request, request]);
    Ok(())
}

/// Asserts that `grow` in `wasm` grows by 1 and reports `request` to the limiter.
#[track_caller]
fn assert_grow_request(wasm: &str, request: (usize, usize, Option<usize>)) -> Result<(), Error> {
    let (mut store, grow) = grow_recorder_setup(wasm)?;
    assert_eq!(grow.call(&mut store, ())?, 1);
    assert_eq!(store.data().requests, [request]);
    Ok(())
}

/// Without a declared maximum the limiter receives the index type's maximum.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn memory_grow_reports_index_type_maximum() -> Result<(), Error> {
    let wasm = r#"
        (module
            (memory 1)
            (func (export "grow") (result i32)
                (memory.grow (i32.const 1))
            )
        )
    "#;
    // `None` on 32-bit hosts, where `2^32` does not fit into `usize`.
    let maximum = usize::try_from(1_u64 << 32).ok();
    assert_grow_request(wasm, (1 << 16, 2 << 16, maximum))
}

/// Without a declared maximum the limiter receives the index type's maximum.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn table_grow_reports_index_type_maximum() -> Result<(), Error> {
    let wasm = r#"
        (module
            (table 1 funcref)
            (func (export "grow") (result i32)
                (table.grow (ref.null func) (i32.const 1))
            )
        )
    "#;
    let maximum = usize::try_from(u32::MAX).ok();
    assert_grow_request(wasm, (1, 2, maximum))
}

/// Without a declared maximum the limiter receives the index type's maximum.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
#[cfg_attr(not(feature = "memory64"), ignore)]
fn memory64_grow_reports_index_type_maximum() -> Result<(), Error> {
    let wasm = r#"
        (module
            (memory i64 1)
            (func (export "grow") (result i32)
                (i32.wrap_i64 (memory.grow (i64.const 1)))
            )
        )
    "#;
    // `2^64` does not fit into `u64`, so this is the largest page-aligned `u64`.
    let maximum = usize::try_from(u64::MAX - (1 << 16) + 1).ok();
    assert_grow_request(wasm, (1 << 16, 2 << 16, maximum))
}

/// Without a declared maximum the limiter receives the index type's maximum.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
#[cfg_attr(not(feature = "memory64"), ignore)]
fn table64_grow_reports_index_type_maximum() -> Result<(), Error> {
    let wasm = r#"
        (module
            (table i64 1 funcref)
            (func (export "grow") (result i32)
                (i32.wrap_i64 (table.grow (ref.null func) (i64.const 1)))
            )
        )
    "#;
    let maximum = usize::try_from(u64::MAX).ok();
    assert_grow_request(wasm, (1, 2, maximum))
}

/// Growth past `usize` is reported to the limiter as the largest page-aligned `usize` and then fails.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
#[cfg_attr(not(feature = "memory64"), ignore)]
fn memory64_grow_past_usize_reports_largest_aligned_size() -> Result<(), Error> {
    let (mut store, grow) = grow_recorder_setup(
        r#"
        (module
            (memory i64 1)
            (func (export "grow") (result i32)
                (i32.wrap_i64 (memory.grow (i64.const -1)))
            )
        )
    "#,
    )?;
    let largest_aligned_byte_size = usize::MAX - (1 << 16) + 1;
    // `None` on 32-bit hosts, where the index type's maximum does not fit into `usize`.
    let maximum = usize::try_from(u64::MAX - (1 << 16) + 1).ok();
    assert_eq!(grow.call(&mut store, ())?, -1);
    assert_eq!(
        store.data().requests,
        [(1 << 16, largest_aligned_byte_size, maximum)]
    );
    assert_eq!(store.data().memory_grow_failures, 1);
    Ok(())
}

/// Table growth whose new size overflows `usize` fails without asking the limiter.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
#[cfg_attr(not(feature = "memory64"), ignore)]
fn table64_grow_past_usize_fails_without_asking_limiter() -> Result<(), Error> {
    let (mut store, grow) = grow_recorder_setup(
        r#"
        (module
            (table i64 1 funcref)
            (func (export "grow") (result i32)
                (i32.wrap_i64 (table.grow (ref.null func) (i64.const -1)))
            )
        )
    "#,
    )?;
    assert_eq!(grow.call(&mut store, ())?, -1);
    assert_eq!(store.data().requests, []);
    assert_eq!(store.data().table_grow_failures, 1);
    Ok(())
}

/// Without a declared maximum the limiter receives the index type's maximum.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn memory_with_1_byte_pages_grow_reports_index_type_maximum() -> Result<(), Error> {
    let wasm = r#"
        (module
            (memory 1 (pagesize 1))
            (func (export "grow") (result i32)
                (memory.grow (i32.const 1))
            )
        )
    "#;
    // `None` on 32-bit hosts, where `2^32` does not fit into `usize`.
    let maximum = usize::try_from(1_u64 << 32).ok();
    assert_grow_request(wasm, (1, 2, maximum))
}

/// Without a declared maximum the limiter receives the index type's maximum.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
#[cfg_attr(not(feature = "memory64"), ignore)]
fn memory64_with_1_byte_pages_grow_reports_index_type_maximum() -> Result<(), Error> {
    let wasm = r#"
        (module
            (memory i64 1 (pagesize 1))
            (func (export "grow") (result i32)
                (i32.wrap_i64 (memory.grow (i64.const 1)))
            )
        )
    "#;
    let maximum = usize::try_from(u64::MAX).ok();
    assert_grow_request(wasm, (1, 2, maximum))
}

/// A declared maximum that does not fit into `usize` is reported as `None`.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
#[cfg_attr(not(feature = "memory64"), ignore)]
fn memory64_grow_reports_none_for_maximum_exceeding_usize() -> Result<(), Error> {
    let wasm = r#"
        (module
            (memory i64 1 0x1_0000_0000_0000)
            (func (export "grow") (result i32)
                (i32.wrap_i64 (memory.grow (i64.const 1)))
            )
        )
    "#;
    // `2^48` pages of 64KiB are `2^64` bytes, which exceeds `usize` on all supported hosts.
    assert_grow_request(wasm, (1 << 16, 2 << 16, None))
}

/// 32-bit memories with 1-byte pages may grow to `u32::MAX - 1` bytes but not to `u32::MAX` bytes.
///
/// Growing to `u32::MAX` bytes fails before the limiter is asked.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn memory_with_1_byte_pages_stays_below_u32_max_bytes() -> Result<(), Error> {
    // `None` on 32-bit hosts, where `2^32` does not fit into `usize`.
    let maximum = usize::try_from(1_u64 << 32).ok();
    let (mut store, grow) = grow_recorder_setup(
        r#"
        (module
            (memory 1 (pagesize 1))
            (func (export "grow") (result i32)
                (memory.grow (i32.const 0xFFFF_FFFD))
            )
        )
    "#,
    )?;
    // Deny the request so that no memory is allocated.
    store.data_mut().allow = false;
    assert_eq!(grow.call(&mut store, ())?, -1);
    assert_eq!(store.data().requests, [(1, 0xFFFF_FFFE, maximum)]);
    assert_eq!(store.data().memory_grow_failures, 0);

    let (mut store, grow) = grow_recorder_setup(
        r#"
        (module
            (memory 1 (pagesize 1))
            (func (export "grow") (result i32)
                (memory.grow (i32.const 0xFFFF_FFFE))
            )
        )
    "#,
    )?;
    store.data_mut().allow = false;
    assert_eq!(grow.call(&mut store, ())?, -1);
    assert_eq!(store.data().requests, []);
    assert_eq!(store.data().memory_grow_failures, 1);
    Ok(())
}

/// A 32-bit memory with 1-byte pages of `u32::MAX` bytes fails to instantiate after asking the limiter.
#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn memory_with_1_byte_pages_of_u32_max_bytes_fails_to_instantiate() -> Result<(), Error> {
    let mut config = Config::default();
    config.wasm_custom_page_sizes(true);
    let engine = Engine::new(&config);
    let mut store = Store::new(
        &engine,
        GrowRecorder {
            allow: true,
            ..GrowRecorder::default()
        },
    );
    store.limiter(|recorder| recorder);
    let module = Module::new(&engine, r#"(module (memory 0xFFFF_FFFF (pagesize 1)))"#)?;
    let error = Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap_err();
    assert!(matches!(
        error.kind(),
        ErrorKind::Instantiation(InstantiationError::FailedToInstantiateMemory(
            MemoryError::MinimumSizeOverflow
        ))
    ));
    // `None` on 32-bit hosts, where `2^32` does not fit into `usize`.
    let maximum = usize::try_from(1_u64 << 32).ok();
    assert_eq!(store.data().requests, [(0, 0xFFFF_FFFF, maximum)]);
    assert_eq!(store.data().memory_grow_failures, 0);
    Ok(())
}
