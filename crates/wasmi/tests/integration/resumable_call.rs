//! Test to assert that resumable call feature works as intended.

use core::slice;
use wasmi::{
    AsContext,
    AsContextMut,
    Caller,
    Config,
    Engine,
    Error,
    Extern,
    Func,
    Linker,
    Module,
    ResumableCall,
    ResumableCallHostTrap,
    Store,
    TrapCode,
    TypedFunc,
    TypedResumableCall,
    TypedResumableCallHostTrap,
    Val,
    ValType,
    errors::ErrorKind,
};

fn test_setup(remaining: u32) -> (Store<TestData>, Linker<TestData>) {
    let mut config = Config::default();
    config.wasm_tail_call(true);
    let engine = Engine::new(&config);
    let store = Store::new(
        &engine,
        TestData {
            _remaining: remaining,
        },
    );
    let linker = <Linker<TestData>>::new(&engine);
    (store, linker)
}

#[derive(Debug)]
pub struct TestData {
    /// How many host calls must be made before returning a non error value.
    _remaining: u32,
}

fn host_trap_common(wasm: &str) -> (Store<TestData>, TypedFunc<(), i32>) {
    let (mut store, mut linker) = test_setup(0);
    // The important part about this test is that this
    // host function has more results than parameters.
    linker
        .func_wrap(
            "env",
            "host_fn",
            |mut _caller: Caller<'_, TestData>| -> Result<i32, Error> { Err(Error::i32_exit(100)) },
        )
        .unwrap();
    // The Wasm defines a single function that calls the
    // host function, returns 10 if the output is 0 and
    // returns 20 otherwise.
    let module = Module::new(store.engine(), wasm).unwrap();
    let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
    let wasm_fn = instance.get_typed_func::<(), i32>(&store, "test").unwrap();
    (store, wasm_fn)
}

pub trait ResumableExt {
    type Results;

    fn assert_finished_with(self, check_results: impl FnOnce(Self::Results) -> bool);
    fn unwrap_resumable_host_trap(self) -> TypedResumableCallHostTrap<Self::Results>;
}

impl<Results> ResumableExt for Result<TypedResumableCall<Results>, Error> {
    type Results = Results;

    fn assert_finished_with(self, check_results: impl FnOnce(Results) -> bool) {
        match self.unwrap() {
            TypedResumableCall::Finished(results) => {
                assert!(check_results(results));
            }
            TypedResumableCall::HostTrap(_) => {
                panic!(
                    "expected `TypedResumableCall::Finished` but found: `TypedResumableCall::HostTrap`"
                )
            }
            TypedResumableCall::OutOfFuel(_) => {
                panic!(
                    "expected `TypedResumableCall::Finished` but found: `TypedResumableCall::OutOfFuel`"
                )
            }
        }
    }

    fn unwrap_resumable_host_trap(self) -> TypedResumableCallHostTrap<Self::Results> {
        match self.unwrap() {
            TypedResumableCall::HostTrap(invocation) => invocation,
            TypedResumableCall::OutOfFuel(_) => {
                panic!("expected resumable host trap but found: `TypedResumableCall::OutOfFuel`")
            }
            TypedResumableCall::Finished(_) => {
                panic!("expected resumable host trap but found: `TypedResumableCall::Finished`")
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn resumable_call_host_trap() {
    let (mut store, wasm_fn) = host_trap_common(
        r#"
        (module
            (import "env" "host_fn" (func $host_fn (result i32)))
            (func (export "test") (result i32)
                (call $host_fn)
            )
        )
        "#,
    );
    let invocation = wasm_fn
        .call_resumable(&mut store, ())
        .unwrap_resumable_host_trap();
    invocation
        .resume(&mut store, &[Val::I32(42)])
        .assert_finished_with(|result| result == 42);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn resumable_call_root_tail_host_trap() {
    let (mut store, wasm_fn) = host_trap_common(
        r#"
        (module
            (import "env" "host_fn" (func $host_fn (result i32)))
            (func (export "test") (result i32)
                (return_call $host_fn)
            )
        )
        "#,
    );
    assert_eq!(
        wasm_fn
            .call_resumable(&mut store, ())
            .unwrap_err()
            .i32_exit_status(),
        Some(100),
    );
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn resumable_call_tail_host_trap() {
    let (mut store, wasm_fn) = host_trap_common(
        r#"
        (module
            (import "env" "host_fn" (func $host (result i32)))
            (func $wasm (result i32)
                (return_call $host)
            )
            (func (export "test") (result i32)
                (call $wasm)
            )
        )
        "#,
    );
    let invocation = wasm_fn
        .call_resumable(&mut store, ())
        .unwrap_resumable_host_trap();
    invocation
        .resume(&mut store, &[Val::I32(42)])
        .assert_finished_with(|result| result == 42);
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn resumable_call_tail_host_trap_results() {
    // The host results must be written to the caller's result slots,
    // not relative to the replaced tail calling frame.
    let (mut store, mut linker) = test_setup(0);
    linker
        .func_wrap("env", "host_fn", |_: i32| -> Result<i32, Error> {
            Err(Error::i32_exit(100))
        })
        .unwrap();
    let wasm = r#"
        (module
            (import "env" "host_fn" (func $host (param i32) (result i32)))
            (func $wasm (param i32 i32) (result i32)
                (return_call $host (local.get 1))
            )
            (func (export "test") (param $a i32) (param $b i32) (param $c i32) (result i32 i32 i32 i32)
                (local.get $a)
                (local.get $b)
                (local.get $c)
                (call $wasm (i32.const 10) (i32.const 20))
            )
        )
    "#;
    let module = Module::new(store.engine(), wasm).unwrap();
    let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
    let wasm_fn = instance
        .get_typed_func::<(i32, i32, i32), (i32, i32, i32, i32)>(&store, "test")
        .unwrap();
    let invocation = wasm_fn
        .call_resumable(&mut store, (1, 2, 3))
        .unwrap_resumable_host_trap();
    invocation
        .resume(&mut store, &[Val::I32(42)])
        .assert_finished_with(|results| results == (1, 2, 3, 42));
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn resumable_call_host_trap_branch() {
    let (mut store, wasm_fn) = host_trap_common(
        r#"
        (module
            (import "env" "host_fn" (func $host_fn (result i32)))
            (func (export "test") (result i32)
                (if (result i32) (i32.ne (call $host_fn) (i32.const 0))
                    (then
                        (i32.const 11) ;; EXPECTED
                    )
                    (else
                        (i32.const 22) ;; FAILURE
                    )
                )
            )
        )
        "#,
    );
    let invocation = wasm_fn
        .call_resumable(&mut store, ())
        .unwrap_resumable_host_trap();
    invocation
        .resume(&mut store, &[Val::I32(42)])
        .assert_finished_with(|result| result == 11);
}

#[test]
fn resumable_call_root_host_trap() {
    let (mut store, _linker) = test_setup(0);
    let host_fn = Func::wrap(&mut store, || -> Result<(), Error> {
        Err(Error::i32_exit(100))
    });
    // Even though the called host function traps we expect a normal error
    // since the host function is the root function of the call and therefore
    // it would not make sense to resume it.
    let error = host_fn
        .call_resumable(&mut store, &[], &mut [])
        .unwrap_err();
    match error.i32_exit_status() {
        Some(100) => {}
        _ => panic!("expected Wasm trap"),
    }
    // The same test for `TypedFunc`:
    let trap = host_fn
        .typed::<(), ()>(&store)
        .unwrap()
        .call_resumable(&mut store, ())
        .unwrap_err();
    assert_eq!(trap.i32_exit_status(), Some(100));
}

#[test]
#[cfg_attr(not(feature = "wat"), ignore)]
fn resumable_call_multiple_host_traps() {
    let (mut store, mut linker) = test_setup(0);
    let host_fn = Func::wrap(&mut store, |input: i32| -> Result<i32, Error> {
        match input {
            1 => Err(Error::i32_exit(10)),
            2 => Err(Error::i32_exit(20)),
            n => Ok(n + 1),
        }
    });
    linker.define("env", "host_fn", host_fn).unwrap();
    let wasm = r#"
            (module
                (import "env" "host_fn" (func $host_fn (param i32) (result i32)))
                (func (export "wasm_fn") (param $wasm_trap i32) (result i32)
                    (local $i i32)
                    (local.set $i (i32.const 0))
                    (local.set $i (call $host_fn (local.get $i))) ;; Ok
                    (local.set $i (call $host_fn (local.get $i))) ;; Trap::i32_exit(1)
                    (local.set $i (call $host_fn (local.get $i))) ;; Trap::i32_exit(2)
                    (local.set $i (call $host_fn (local.get $i))) ;; Ok
                    (if (i32.eq (local.get $wasm_trap) (i32.const 1))
                        (then unreachable)                        ;; trap in Wasm if $wasm_trap == 1
                    )
                    (local.get $i)                                ;; return i == 4
                )
            )
            "#;
    let module = Module::new(store.engine(), wasm).unwrap();
    let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
    let wasm_fn = instance
        .get_export(&store, "wasm_fn")
        .and_then(Extern::into_func)
        .unwrap();

    run_test(wasm_fn, &mut store, false);
    run_test(wasm_fn, &mut store, true);
    run_test_typed(wasm_fn, &mut store, false);
    run_test_typed(wasm_fn, &mut store, true);
}

trait AssertResumable {
    type Results;
    type Invocation;

    fn assert_resumable(
        self,
        store: &Store<TestData>,
        exit_status: i32,
        host_results: &[ValType],
    ) -> Self::Invocation;
    fn unwrap_finished(self) -> Self::Results;
}

impl AssertResumable for Result<ResumableCall, Error> {
    type Results = ();
    type Invocation = ResumableCallHostTrap;

    fn assert_resumable(
        self,
        store: &Store<TestData>,
        exit_status: i32,
        host_results: &[ValType],
    ) -> Self::Invocation {
        match self.unwrap() {
            ResumableCall::HostTrap(invocation) => {
                assert_eq!(invocation.host_error().i32_exit_status(), Some(exit_status));
                assert_eq!(invocation.host_func().ty(store).results(), host_results,);
                invocation
            }
            ResumableCall::OutOfFuel(_) => panic!("expected `HostTrap` but found: `OutOfFuel`"),
            ResumableCall::Finished => panic!("expected `HostTrap` but found: `Finished`"),
        }
    }

    fn unwrap_finished(self) -> Self::Results {
        match self.unwrap() {
            ResumableCall::Finished => (),
            ResumableCall::HostTrap(_) => panic!("expected `Finished` but found: `HostTrap`"),
            ResumableCall::OutOfFuel(_) => panic!("expected `Finished` but found: `OutOfFuel`"),
        }
    }
}

fn run_test(wasm_fn: Func, store: &mut Store<TestData>, wasm_trap: bool) {
    let mut results = Val::I32(0);
    let invocation = wasm_fn
        .call_resumable(
            store.as_context_mut(),
            &[Val::I32(wasm_trap as i32)],
            slice::from_mut(&mut results),
        )
        .assert_resumable(store, 10, &[ValType::I32]);
    let invocation = invocation
        .resume(
            store.as_context_mut(),
            &[Val::I32(2)],
            slice::from_mut(&mut results),
        )
        .assert_resumable(store, 20, &[ValType::I32]);
    let call = invocation.resume(store, &[Val::I32(3)], slice::from_mut(&mut results));
    if wasm_trap {
        match call.unwrap_err().kind() {
            ErrorKind::TrapCode(trap) => {
                assert!(matches!(trap, TrapCode::UnreachableCodeReached,));
            }
            _ => panic!("expected Wasm trap"),
        }
    } else {
        call.unwrap_finished();
        assert_eq!(results.i32(), Some(4));
    }
}

impl<Results> AssertResumable for Result<TypedResumableCall<Results>, Error> {
    type Results = Results;
    type Invocation = TypedResumableCallHostTrap<Results>;

    fn assert_resumable(
        self,
        store: &Store<TestData>,
        exit_status: i32,
        host_results: &[ValType],
    ) -> Self::Invocation {
        match self.unwrap() {
            TypedResumableCall::HostTrap(invocation) => {
                assert_eq!(invocation.host_error().i32_exit_status(), Some(exit_status));
                assert_eq!(invocation.host_func().ty(store).results(), host_results,);
                invocation
            }
            TypedResumableCall::OutOfFuel(_) => {
                panic!("expected `HostTrap` but found: `OutOfFuel`")
            }
            TypedResumableCall::Finished(_) => panic!("expected `HostTrap` but found: `Finished`"),
        }
    }

    fn unwrap_finished(self) -> Self::Results {
        match self.unwrap() {
            TypedResumableCall::Finished(results) => results,
            TypedResumableCall::HostTrap(_) => panic!("expected `Finished` but found: `HostTrap`"),
            TypedResumableCall::OutOfFuel(_) => {
                panic!("expected `Finished` but found: `OutOfFuel`")
            }
        }
    }
}

fn run_test_typed(wasm_fn: Func, store: &mut Store<TestData>, wasm_trap: bool) {
    let invocation = wasm_fn
        .typed::<i32, i32>(store.as_context())
        .unwrap()
        .call_resumable(store.as_context_mut(), wasm_trap as i32)
        .assert_resumable(store, 10, &[ValType::I32]);
    let invocation = invocation
        .resume(store.as_context_mut(), &[Val::I32(2)])
        .assert_resumable(store, 20, &[ValType::I32]);
    let call = invocation.resume(store, &[Val::I32(3)]);
    if wasm_trap {
        match call.unwrap_err().kind() {
            ErrorKind::TrapCode(trap) => {
                assert!(matches!(trap, TrapCode::UnreachableCodeReached,));
            }
            _ => panic!("expected Wasm trap"),
        }
    } else {
        assert_eq!(call.unwrap_finished(), 4);
    }
}

/// Runs `test` of `wasm` out of fuel at its `grow` operator and resumes it.
///
/// Asserts that `test` resumed at the `grow` operator by checking that the
/// increment of `$counter` that precedes it was executed exactly once.
fn resumable_call_out_of_fuel_at_grow(wasm: &str, delta: i32) {
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let mut store = <Store<()>>::new(&engine, ());
    let module = Module::new(&engine, wasm).unwrap();
    let instance = Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let test = instance.get_typed_func::<i32, i32>(&store, "test").unwrap();
    let counter = instance.get_global(&store, "counter").unwrap();
    store.set_fuel(1_000).unwrap();
    let TypedResumableCall::OutOfFuel(invocation) = test.call_resumable(&mut store, delta).unwrap()
    else {
        panic!("expected `TypedResumableCall::OutOfFuel`")
    };
    assert_eq!(counter.get(&store).i32(), Some(1));
    store.set_fuel(1_000_000).unwrap();
    let TypedResumableCall::Finished(result) = invocation.resume(&mut store).unwrap() else {
        panic!("expected `TypedResumableCall::Finished`")
    };
    assert_eq!(result, 0);
    assert_eq!(counter.get(&store).i32(), Some(1));
}

#[test]
fn resumable_call_out_of_fuel_memory_grow() {
    resumable_call_out_of_fuel_at_grow(
        r#"
        (module
            (memory 0)
            (global $counter (export "counter") (mut i32) (i32.const 0))
            (func (export "test") (param $delta i32) (result i32)
                (global.set $counter (i32.add (global.get $counter) (i32.const 1)))
                (memory.grow (local.get $delta))
            )
        )
    "#,
        2,
    );
}

#[test]
fn resumable_call_out_of_fuel_table_grow() {
    resumable_call_out_of_fuel_at_grow(
        r#"
        (module
            (table $t 0 funcref)
            (global $counter (export "counter") (mut i32) (i32.const 0))
            (func (export "test") (param $delta i32) (result i32)
                (global.set $counter (i32.add (global.get $counter) (i32.const 1)))
                (table.grow $t (ref.null func) (local.get $delta))
            )
        )
    "#,
        100_000,
    );
}

#[test]
#[should_panic(expected = "resumed a call on a store that did not start it")]
fn resumable_call_out_of_fuel_resume_on_other_store() {
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let wasm = r#"
        (module
            (func (export "test") (result i32)
                (loop $continue (br $continue))
                (i32.const 0)
            )
        )
    "#;
    let module = Module::new(&engine, wasm).unwrap();
    let mut store = <Store<()>>::new(&engine, ());
    let instance = Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let test = instance.get_typed_func::<(), i32>(&store, "test").unwrap();
    store.set_fuel(1_000).unwrap();
    let TypedResumableCall::OutOfFuel(invocation) = test.call_resumable(&mut store, ()).unwrap()
    else {
        panic!("expected `TypedResumableCall::OutOfFuel`")
    };
    // Resuming on a `Store` that does not own the call must not execute the
    // suspended frames which still refer to the instance of `store`.
    let mut other = <Store<()>>::new(&engine, ());
    other.set_fuel(1_000).unwrap();
    _ = invocation.resume(&mut other);
}

/// How the table index of an indirect call is provided.
#[derive(Copy, Clone)]
enum CallIndex {
    /// The index is a constant and therefore lives in a stack slot.
    Const,
    /// The index is computed and therefore lives in a register.
    Computed,
}

/// A module whose `main` is small enough to translate but whose callee is not,
/// so that fuel runs out while the callee is lazily translated.
///
/// Before the call `main` increments the `count` global, so that resuming
/// can be checked to not execute the caller's side effects twice.
///
/// The callee `$helper` sits at table index 1 and returns 2. The decoy `$other`
/// at table index 0 returns 1 so that a stale table index is caught.
fn lazy_callee_wasm(call_op: &str, index: CallIndex) -> String {
    let body = "(drop (i32.add (i32.const 1) (i32.const 1)))\n".repeat(2_000);
    let index = match index {
        CallIndex::Const => "(i32.const 1)",
        CallIndex::Computed => "(i32.add (local.get $i) (i32.const 1))",
    };
    let call = match call_op {
        "call" | "return_call" => format!("({call_op} $helper)"),
        "call_indirect" | "return_call_indirect" => {
            format!("({call_op} (type $t) {index})")
        }
        unknown => panic!("unknown call operator: {unknown}"),
    };
    format!(
        r#"
        (module
            (type $t (func (result i32)))
            (global $count (export "count") (mut i32) (i32.const 0))
            (table 2 2 funcref)
            (elem (i32.const 0) $other $helper)
            (func $other (type $t) (i32.const 1))
            (func $helper (type $t) {body} (i32.const 2))
            (func (export "main") (param $i i32) (result i32)
                (global.set $count (i32.add (global.get $count) (i32.const 1)))
                {call}
            )
        )
        "#
    )
}

/// Runs `main` with too little fuel to translate the callee, then resumes it
/// until it finishes, granting the fuel the engine asks for each time.
fn assert_lazy_callee_resumes(call_op: &str, index: CallIndex) {
    let mut config = Config::default();
    config.wasm_tail_call(true);
    config.consume_fuel(true);
    config.compilation_mode(wasmi::CompilationMode::LazyTranslation);
    let engine = Engine::new(&config);
    let mut store = <Store<()>>::new(&engine, ());
    store.set_fuel(10_000).unwrap();
    let module = Module::new(&engine, lazy_callee_wasm(call_op, index)).unwrap();
    let instance = <Linker<()>>::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let main = instance.get_typed_func::<i32, i32>(&store, "main").unwrap();
    let count = instance.get_global(&store, "count").unwrap();

    let mut call = main.call_resumable(&mut store, 0).unwrap();
    let mut resumptions = 0;
    loop {
        match call {
            TypedResumableCall::Finished(result) => {
                assert_eq!(result, 2);
                assert!(resumptions > 0, "expected at least one out of fuel pause");
                assert_eq!(count.get(&store).i32(), Some(1));
                return;
            }
            TypedResumableCall::OutOfFuel(invocation) => {
                let required = invocation.required_fuel();
                store
                    .set_fuel(store.get_fuel().unwrap() + required)
                    .unwrap();
                call = invocation.resume(&mut store).unwrap();
                resumptions += 1;
                assert!(resumptions < 100, "too many resumptions");
            }
            TypedResumableCall::HostTrap(_) => panic!("unexpected host trap"),
        }
    }
}

#[test]
fn resumable_out_of_fuel_translating_callee_of_call() {
    assert_lazy_callee_resumes("call", CallIndex::Const);
}

#[test]
fn resumable_out_of_fuel_translating_callee_of_return_call() {
    assert_lazy_callee_resumes("return_call", CallIndex::Const);
}

#[test]
fn resumable_out_of_fuel_translating_callee_of_call_indirect() {
    assert_lazy_callee_resumes("call_indirect", CallIndex::Const);
}

#[test]
fn resumable_out_of_fuel_translating_callee_of_call_indirect_computed() {
    assert_lazy_callee_resumes("call_indirect", CallIndex::Computed);
}

#[test]
fn resumable_out_of_fuel_translating_callee_of_return_call_indirect() {
    assert_lazy_callee_resumes("return_call_indirect", CallIndex::Const);
}

#[test]
fn resumable_out_of_fuel_translating_callee_of_return_call_indirect_computed() {
    assert_lazy_callee_resumes("return_call_indirect", CallIndex::Computed);
}
