//! Regression tests for deeply nested `extended-const` expressions.
//! Their evaluation and drop used to recurse once per operator and overflowed the native stack.

use wasmi::{Engine, Global, Linker, Module, Mutability, Store, Val};

const DEPTH: usize = 100_000;

/// Returns a module with an exported global `g` of type `ty` initialized by `base` followed by
/// `DEPTH` repetitions of `step`.
fn chain_wat(import: bool, ty: &str, base: &str, step: &str) -> String {
    let import = match import {
        true => format!(r#"(import "env" "base" (global $base {ty}))"#),
        false => String::new(),
    };
    let steps = step.repeat(DEPTH);
    format!(r#"(module {import} (global (export "g") {ty} {base} {steps}))"#)
}

fn eval_global(wat: &str, base: Option<Val>) -> Val {
    let engine = Engine::default();
    let module = Module::new(&engine, wat).unwrap();
    let mut store = Store::new(&engine, ());
    let mut linker = <Linker<()>>::new(&engine);
    if let Some(base) = base {
        let base = Global::new(&mut store, base, Mutability::Const);
        linker.define("env", "base", base).unwrap();
    }
    let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
    instance.get_global(&store, "g").unwrap().get(&store)
}

#[test]
#[cfg_attr(miri, ignore)]
fn deep_const_expr_of_constants() {
    let wat = chain_wat(false, "i32", "i32.const 0", " i32.const 1 i32.add");
    assert_eq!(eval_global(&wat, None).i32(), Some(DEPTH as i32));
}

#[test]
#[cfg_attr(miri, ignore)]
fn deep_const_expr_of_imported_global() {
    let wat = chain_wat(true, "i64", "global.get $base", " i64.const 3 i64.sub");
    let value = eval_global(&wat, Some(Val::I64(7)));
    assert_eq!(value.i64(), Some(7 - 3 * DEPTH as i64));
}

#[test]
#[cfg_attr(miri, ignore)]
fn deep_const_expr_drop() {
    let wat = chain_wat(true, "i32", "global.get $base", " i32.const 1 i32.add");
    let engine = Engine::default();
    drop(Module::new(&engine, &wat).unwrap());
}
