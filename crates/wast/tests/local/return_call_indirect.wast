(module
    ;; Regression test: an indirectly tail called host function that grows `(memory 0)`
    ;; must not leave a stale `(memory 0)` cache in the caller's caller.

    (import "wasmitest" "memory" (memory 0))
    (import "wasmitest" "memory-grow" (func $memory-grow (param i32) (result i32)))
    (type $ty (func (param i32) (result i32)))
    (table $t funcref (elem $memory-grow))
    (func $tail-call-memory-grow (result i32)
        (return_call_indirect $t (type $ty)
            (i32.const 1) ;; delta
            (i32.const 0) ;; index
        )
    )
    (func (export "return-call-memory-grow") (result i32)
        (local $ptr i32)
        ;; `$ptr` points to the first byte of the new page.
        ;; Note: it must be dynamic since constant addresses bypass the `(memory 0)` cache.
        (local.set $ptr
            (i32.mul
                (call $tail-call-memory-grow)
                (i32.const 65536)
            )
        )
        (i32.store8 (local.get $ptr) (i32.const 42))
        (i32.load8_u (local.get $ptr))
    )
)
(assert_return (invoke "return-call-memory-grow") (i32.const 42))
