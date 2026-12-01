//! Data structures to represents Wasm constant expressions.
//!
//! This has built-in support for the `extended-const` Wasm proposal.

use super::{FuncIdx, MaybeDebug};
use crate::core::{RawRef, RawVal, wasm};
use alloc::{boxed::Box, vec::Vec};
#[cfg(not(feature = "debug"))]
use core::fmt;

#[cfg(feature = "simd")]
use crate::V128;

/// Types that allow evaluation given an evaluation context.
pub trait Eval {
    /// Evaluates `self` given an [`EvalContext`].
    fn eval(&self, ctx: &dyn EvalContext) -> Option<Val>;
}

/// A [`ConstExpr`] evaluation context.
///
/// Required for evaluating a [`ConstExpr`].
pub trait EvalContext {
    /// Returns the value of the global at `index` within the context `self` if any.
    ///
    /// Returns `None` if `self` cannot find or resolve the global at `index`.
    fn get_global(&self, index: u32) -> Option<RawVal>;

    /// Returns the function reference at `index` within the context `self` if any.
    ///
    /// Returns `None` if `self` cannot find or resolve the function at `index`.
    fn get_func(&self, index: u32) -> Option<RawRef>;
}

/// An empty evaluation context.
pub struct EmptyEvalContext;

impl EvalContext for EmptyEvalContext {
    fn get_global(&self, _index: u32) -> Option<RawVal> {
        None
    }

    fn get_func(&self, _index: u32) -> Option<RawRef> {
        None
    }
}

/// An operator of a [`ConstExpr`].
#[derive(Debug, Copy, Clone)]
enum ConstOp {
    /// A constant value: `{i32,i64,f32,f64,v128}.const` or `ref.null`.
    Const(RawVal),
    /// A Wasm `global.get index` operator.
    GlobalGet(u32),
    /// A Wasm `ref.func index` operator.
    RefFunc(u32),
    /// A Wasm `i32.add` operator.
    I32Add,
    /// A Wasm `i32.sub` operator.
    I32Sub,
    /// A Wasm `i32.mul` operator.
    I32Mul,
    /// A Wasm `i64.add` operator.
    I64Add,
    /// A Wasm `i64.sub` operator.
    I64Sub,
    /// A Wasm `i64.mul` operator.
    I64Mul,
}

impl ConstOp {
    /// Evaluates `self` using `stack` for the operands of binary operators.
    ///
    /// Returns `None` if `ctx` cannot resolve a `global.get` or `ref.func` operator.
    fn eval(self, ctx: &dyn EvalContext, stack: &mut Vec<RawVal>) -> Option<RawVal> {
        fn binary<T>(stack: &mut Vec<RawVal>, f: fn(T, T) -> T) -> Option<RawVal>
        where
            T: From<RawVal> + Into<RawVal>,
        {
            let rhs = stack.pop()?;
            let lhs = stack.pop()?;
            Some(f(lhs.into(), rhs.into()).into())
        }
        match self {
            Self::Const(value) => Some(value),
            Self::GlobalGet(index) => ctx.get_global(index),
            Self::RefFunc(index) => ctx.get_func(index).map(RawVal::from),
            Self::I32Add => binary(stack, wasm::i32_add),
            Self::I32Sub => binary(stack, wasm::i32_sub),
            Self::I32Mul => binary(stack, wasm::i32_mul),
            Self::I64Add => binary(stack, wasm::i64_add),
            Self::I64Sub => binary(stack, wasm::i64_sub),
            Self::I64Mul => binary(stack, wasm::i64_mul),
        }
    }
}


impl Val {
    /// Returns the underlying [`ConstVal`] of `self` or `None`.
    ///
    /// Returns `None` if `self` is a non-null reference value.
    fn as_const_or_none(&self) -> Option<ConstVal> {
        let value = match *self {
            Self::I32(value) => value.into(),
            Self::I64(value) => value.into(),
            Self::F32(value) => value.to_float().into(),
            Self::F64(value) => value.to_float().into(),
            #[cfg(feature = "simd")]
            Self::V128(value) => value.into(),
            Self::FuncRef(Nullable::Null) => ConstVal::Null(RefType::Func),
            Self::ExternRef(Nullable::Null) => ConstVal::Null(RefType::Extern),
            _ => return None,
        };
        Some(value)
    }
}
/// The operators of a [`ConstExpr`] in postfix order.
#[derive(Debug)]
enum ConstOps {
    /// A single operator: the common case which requires no heap allocation.
    One(ConstOp),
    /// Multiple operators, e.g. `extended-const` arithmetic.
    Many(Box<[ConstOp]>),
}

/// A Wasm constant expression.
///
/// These are used to determine the offsets of memory data
/// and table element segments as well as the initial value
/// of global variables.
///
/// # Note
///
/// Evaluation yields untyped values since Wasm validation guarantees that
/// constant expressions are well typed. Users provide the type where needed.
#[cfg_attr(feature = "debug", derive(Debug))]
pub struct ConstExpr {
    /// The operators of the [`ConstExpr`].
    ops: ConstOps,
}

#[cfg(not(feature = "debug"))]
impl fmt::Debug for ConstExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConstExpr { .. }")
    }
}

impl ConstExpr {
    /// Creates a new [`ConstExpr`] from the given Wasm [`ConstExpr`].
    ///
    /// # Note
    ///
    /// The constructor assumes that Wasm validation already succeeded
    /// on the input Wasm [`ConstExpr`].
    pub fn new(expr: wasmparser::ConstExpr<'_>) -> Self {
        use wasmparser::Operator as WasmOp;

        let mut reader = expr.get_operators_reader();
        // Note: `next` holds the most recent operator so that single operator
        //       expressions, the common case, do not require a heap allocation.
        let mut next = None;
        let mut ops = Vec::new();
        loop {
            let wasm_op = reader
                .read()
                .unwrap_or_else(|error| panic!("invalid const expression operator: {error}"));
            let op = match wasm_op {
                WasmOp::I32Const { value } => ConstOp::Const(value.into()),
                WasmOp::I64Const { value } => ConstOp::Const(value.into()),
                WasmOp::F32Const { value } => ConstOp::Const(value.bits().into()),
                WasmOp::F64Const { value } => ConstOp::Const(value.bits().into()),
                #[cfg(feature = "simd")]
                WasmOp::V128Const { value } => {
                    ConstOp::Const(V128::from(value.i128() as u128).into())
                }
                WasmOp::RefNull { .. } => ConstOp::Const(RawRef::null().into()),
                WasmOp::GlobalGet { global_index } => ConstOp::GlobalGet(global_index),
                WasmOp::RefFunc { function_index } => ConstOp::RefFunc(function_index),
                WasmOp::I32Add => ConstOp::I32Add,
                WasmOp::I32Sub => ConstOp::I32Sub,
                WasmOp::I32Mul => ConstOp::I32Mul,
                WasmOp::I64Add => ConstOp::I64Add,
                WasmOp::I64Sub => ConstOp::I64Sub,
                WasmOp::I64Mul => ConstOp::I64Mul,
                WasmOp::End => break,
                op => panic!(
                    "unexpected Wasm const expression operator: {:?}",
                    MaybeDebug(&op)
                ),
            };
            if let Some(prev) = next.replace(op) {
                ops.push(prev);
            }
        }
        reader
            .ensure_end()
            .expect("Wasm validation requires const expressions to have an `end`");
        let last = next.expect("Wasm validation requires const expressions to be non-empty");
        let ops = match ops.is_empty() {
            true => ConstOps::One(last),
            false => {
                ops.push(last);
                ConstOps::Many(ops.into_boxed_slice())
            }
        };
        Self { ops }
    }

    /// Returns `Some(index)` if the [`ConstExpr`] is a `funcref(index)`.
    ///
    /// Otherwise returns `None`.
    pub fn funcref(&self) -> Option<FuncIdx> {
        if let ConstOps::One(ConstOp::RefFunc(index)) = self.ops {
            return Some(FuncIdx::from(index));
        }
        None
    }
}

/// Evaluates [`ConstExpr`]s.
///
/// Reuse a [`ConstExprEvaluator`] across evaluations to avoid repeated stack allocations.
#[derive(Debug, Default)]
pub struct ConstExprEvaluator {
    /// The value stack used for evaluation.
    stack: Vec<RawVal>,
}

impl ConstExprEvaluator {
    /// Resets `self` for reuse.
    pub fn clear(&mut self) {
        self.stack.clear();
    }
}

impl ConstExprEvaluator {
    /// Evaluates `expr` given the [`EvalContext`].
    ///
    /// Returns `None` if `ctx` cannot resolve a `global.get` or `ref.func` operator.
    pub fn eval(&mut self, expr: &ConstExpr, ctx: &dyn EvalContext) -> Option<RawVal> {
        self.stack.clear();
        let ops = match &expr.ops {
            ConstOps::One(op) => return op.eval(ctx, &mut self.stack),
            ConstOps::Many(ops) => ops,
        };
        for op in ops {
            let value = op.eval(ctx, &mut self.stack)?;
            self.stack.push(value);
        }
        self.stack.pop()
    }
}
