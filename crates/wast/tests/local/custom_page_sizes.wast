;; A 32-bit memory with 1-byte pages stays below `u32::MAX` bytes, so that
;; a successful `memory.grow` by 0 never returns -1, which signals failure.
(module
  (memory 1 (pagesize 1))
  (func (export "grow") (param i32) (result i32) (memory.grow (local.get 0)))
  (func (export "size") (result i32) (memory.size))
)
(assert_return (invoke "grow" (i32.const -2)) (i32.const -1))
(assert_return (invoke "size") (i32.const 1))
(assert_unlinkable
  (module (memory 0xFFFF_FFFF (pagesize 1)))
  "memory minimum size"
)
