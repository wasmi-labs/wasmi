(module
    ;; Wasmi lowers `i8x16.shuffle` masks that move whole 64-bit or 32-bit lanes
    ;; to dedicated ops. Operands are `a = 0..15` and `b = 16..31`, so every
    ;; result equals its mask.
    (func (export "i64x2.lo-lo") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 0 1 2 3 4 5 6 7 16 17 18 19 20 21 22 23
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i64x2.hi-hi") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 8 9 10 11 12 13 14 15 24 25 26 27 28 29 30 31
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i64x2.lo-hi") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 0 1 2 3 4 5 6 7 24 25 26 27 28 29 30 31
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i64x2.b-hi-a-lo") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 24 25 26 27 28 29 30 31 0 1 2 3 4 5 6 7
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i64x2.splat-a-hi") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 8 9 10 11 12 13 14 15 8 9 10 11 12 13 14 15
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i32x4.swap-splat") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 4 5 6 7 0 1 2 3 0 1 2 3 0 1 2 3
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i32x4.interleave-lo") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 0 1 2 3 16 17 18 19 4 5 6 7 20 21 22 23
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i32x4.reverse") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 12 13 14 15 8 9 10 11 4 5 6 7 0 1 2 3
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i32x4.splat-b-3") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 28 29 30 31 28 29 30 31 28 29 30 31 28 29 30 31
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i32x4.unaligned-for-i64x2") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 4 5 6 7 8 9 10 11 16 17 18 19 20 21 22 23
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i8x16.misaligned") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i8x16.swapped-bytes") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 0 1 3 2 4 5 6 7 8 9 10 11 12 13 14 15
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i8x16.i16-lanes") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 0 1 16 17 2 3 18 19 4 5 20 21 6 7 22 23
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i8x16.last-lane-broken") (param $a v128) (param $b v128) (result v128)
        (i8x16.shuffle 4 5 6 7 0 1 2 3 8 9 10 11 12 13 14 13
            (local.get $a)
            (local.get $b)
        )
    )
    (func (export "i64x2.lo-lo.const-rhs") (param $a v128) (result v128)
        (i8x16.shuffle 0 1 2 3 4 5 6 7 16 17 18 19 20 21 22 23
            (local.get $a)
            (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
        )
    )
    (func (export "i64x2.lo-lo.same-operand") (param $a v128) (result v128)
        (i8x16.shuffle 0 1 2 3 4 5 6 7 16 17 18 19 20 21 22 23
            (local.get $a)
            (local.get $a)
        )
    )
    (func (export "i64x2.lo-lo.result-to-lhs") (param $a v128) (param $b v128) (result v128)
        (local.set $a
            (i8x16.shuffle 0 1 2 3 4 5 6 7 16 17 18 19 20 21 22 23
                (local.get $a)
                (local.get $b)
            )
        )
        (local.get $a)
    )
    (func (export "i64x2.hi-hi.const-rhs") (param $a v128) (result v128)
        (i8x16.shuffle 8 9 10 11 12 13 14 15 24 25 26 27 28 29 30 31
            (local.get $a)
            (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
        )
    )
    (func (export "i64x2.hi-hi.same-operand") (param $a v128) (result v128)
        (i8x16.shuffle 8 9 10 11 12 13 14 15 24 25 26 27 28 29 30 31
            (local.get $a)
            (local.get $a)
        )
    )
    (func (export "i64x2.hi-hi.result-to-lhs") (param $a v128) (param $b v128) (result v128)
        (local.set $a
            (i8x16.shuffle 8 9 10 11 12 13 14 15 24 25 26 27 28 29 30 31
                (local.get $a)
                (local.get $b)
            )
        )
        (local.get $a)
    )
    (func (export "i64x2.lo-hi.const-rhs") (param $a v128) (result v128)
        (i8x16.shuffle 0 1 2 3 4 5 6 7 24 25 26 27 28 29 30 31
            (local.get $a)
            (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
        )
    )
    (func (export "i64x2.lo-hi.same-operand") (param $a v128) (result v128)
        (i8x16.shuffle 0 1 2 3 4 5 6 7 24 25 26 27 28 29 30 31
            (local.get $a)
            (local.get $a)
        )
    )
    (func (export "i64x2.lo-hi.result-to-lhs") (param $a v128) (param $b v128) (result v128)
        (local.set $a
            (i8x16.shuffle 0 1 2 3 4 5 6 7 24 25 26 27 28 29 30 31
                (local.get $a)
                (local.get $b)
            )
        )
        (local.get $a)
    )
    (func (export "i32x4.interleave-lo.const-rhs") (param $a v128) (result v128)
        (i8x16.shuffle 0 1 2 3 16 17 18 19 4 5 6 7 20 21 22 23
            (local.get $a)
            (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
        )
    )
    (func (export "i32x4.interleave-lo.same-operand") (param $a v128) (result v128)
        (i8x16.shuffle 0 1 2 3 16 17 18 19 4 5 6 7 20 21 22 23
            (local.get $a)
            (local.get $a)
        )
    )
    (func (export "i32x4.interleave-lo.result-to-lhs") (param $a v128) (param $b v128) (result v128)
        (local.set $a
            (i8x16.shuffle 0 1 2 3 16 17 18 19 4 5 6 7 20 21 22 23
                (local.get $a)
                (local.get $b)
            )
        )
        (local.get $a)
    )
    (func (export "i8x16.misaligned.const-rhs") (param $a v128) (result v128)
        (i8x16.shuffle 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16
            (local.get $a)
            (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
        )
    )
    (func (export "i8x16.misaligned.same-operand") (param $a v128) (result v128)
        (i8x16.shuffle 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16
            (local.get $a)
            (local.get $a)
        )
    )
    (func (export "i8x16.misaligned.result-to-lhs") (param $a v128) (param $b v128) (result v128)
        (local.set $a
            (i8x16.shuffle 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16
                (local.get $a)
                (local.get $b)
            )
        )
        (local.get $a)
    )
)
(assert_return
    (invoke "i64x2.lo-lo"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 0 1 2 3 4 5 6 7 16 17 18 19 20 21 22 23)
)
(assert_return
    (invoke "i64x2.hi-hi"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 8 9 10 11 12 13 14 15 24 25 26 27 28 29 30 31)
)
(assert_return
    (invoke "i64x2.lo-hi"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 0 1 2 3 4 5 6 7 24 25 26 27 28 29 30 31)
)
(assert_return
    (invoke "i64x2.b-hi-a-lo"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 24 25 26 27 28 29 30 31 0 1 2 3 4 5 6 7)
)
(assert_return
    (invoke "i64x2.splat-a-hi"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 8 9 10 11 12 13 14 15 8 9 10 11 12 13 14 15)
)
(assert_return
    (invoke "i32x4.swap-splat"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 4 5 6 7 0 1 2 3 0 1 2 3 0 1 2 3)
)
(assert_return
    (invoke "i32x4.interleave-lo"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 0 1 2 3 16 17 18 19 4 5 6 7 20 21 22 23)
)
(assert_return
    (invoke "i32x4.reverse"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 12 13 14 15 8 9 10 11 4 5 6 7 0 1 2 3)
)
(assert_return
    (invoke "i32x4.splat-b-3"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 28 29 30 31 28 29 30 31 28 29 30 31 28 29 30 31)
)
(assert_return
    (invoke "i32x4.unaligned-for-i64x2"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 4 5 6 7 8 9 10 11 16 17 18 19 20 21 22 23)
)
(assert_return
    (invoke "i8x16.misaligned"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16)
)
(assert_return
    (invoke "i8x16.swapped-bytes"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 0 1 3 2 4 5 6 7 8 9 10 11 12 13 14 15)
)
(assert_return
    (invoke "i8x16.i16-lanes"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 0 1 16 17 2 3 18 19 4 5 20 21 6 7 22 23)
)
(assert_return
    (invoke "i8x16.last-lane-broken"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 4 5 6 7 0 1 2 3 8 9 10 11 12 13 14 13)
)
(assert_return
    (invoke "i64x2.lo-lo.const-rhs"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
    )
    (v128.const i8x16 0 1 2 3 4 5 6 7 16 17 18 19 20 21 22 23)
)
(assert_return
    (invoke "i64x2.lo-lo.same-operand"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
    )
    (v128.const i8x16 0 1 2 3 4 5 6 7 0 1 2 3 4 5 6 7)
)
(assert_return
    (invoke "i64x2.lo-lo.result-to-lhs"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 0 1 2 3 4 5 6 7 16 17 18 19 20 21 22 23)
)
(assert_return
    (invoke "i64x2.hi-hi.const-rhs"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
    )
    (v128.const i8x16 8 9 10 11 12 13 14 15 24 25 26 27 28 29 30 31)
)
(assert_return
    (invoke "i64x2.hi-hi.same-operand"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
    )
    (v128.const i8x16 8 9 10 11 12 13 14 15 8 9 10 11 12 13 14 15)
)
(assert_return
    (invoke "i64x2.hi-hi.result-to-lhs"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 8 9 10 11 12 13 14 15 24 25 26 27 28 29 30 31)
)
(assert_return
    (invoke "i64x2.lo-hi.const-rhs"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
    )
    (v128.const i8x16 0 1 2 3 4 5 6 7 24 25 26 27 28 29 30 31)
)
(assert_return
    (invoke "i64x2.lo-hi.same-operand"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
    )
    (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
)
(assert_return
    (invoke "i64x2.lo-hi.result-to-lhs"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 0 1 2 3 4 5 6 7 24 25 26 27 28 29 30 31)
)
(assert_return
    (invoke "i32x4.interleave-lo.const-rhs"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
    )
    (v128.const i8x16 0 1 2 3 16 17 18 19 4 5 6 7 20 21 22 23)
)
(assert_return
    (invoke "i32x4.interleave-lo.same-operand"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
    )
    (v128.const i8x16 0 1 2 3 0 1 2 3 4 5 6 7 4 5 6 7)
)
(assert_return
    (invoke "i32x4.interleave-lo.result-to-lhs"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 0 1 2 3 16 17 18 19 4 5 6 7 20 21 22 23)
)
(assert_return
    (invoke "i8x16.misaligned.const-rhs"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
    )
    (v128.const i8x16 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16)
)
(assert_return
    (invoke "i8x16.misaligned.same-operand"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
    )
    (v128.const i8x16 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 0)
)
(assert_return
    (invoke "i8x16.misaligned.result-to-lhs"
        (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
        (v128.const i8x16 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
    )
    (v128.const i8x16 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16)
)
