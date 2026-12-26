# Changelog

All notable changes to this project will be documented in this file.

The format is loosely based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Additionally we have an `Internal` section for changes that are of interest to developers.

Dates in this file are formattes as `YYYY-MM-DD`.

## Unreleased

### Added

- Added the `compilation-mode` crate feature, enabled by default. [#2172]
  - Without it, `CompilationMode` and `Config::compilation_mode` do not exist and Wasmi always uses
    `CompilationMode::LazyTranslation`, shrinking Wasmi's binary size if `validate` is enabled.
  - Thanks to [Alix ANNERAUD](https://github.com/AlixANNERAUD) for implementing the feature!
- Added `TypedResumableCallHostTrap::into_host_error`. [#2184]

### Changed

- `MemoryType::new[64]` and `TableType::new[64]` now return `Result` instead of panicking on invalid limits. [#2180]
  - This mirrors Wasmtime and also applies to `wasmi_core::TableType::new[64]`.
  - Added `TableError::InvalidTableType`.
- Marked Wasmi's public error enums and `TrapCode` as `#[non_exhaustive]`. [#2183]
- Redesigned the `FuelCosts` trait and made it public so users can customize dynamic fuel costs. [#2191]
  - `Config::fuel_cost` now takes `impl FuelCosts` and `DefaultFuelCosts` provides Wasmi's defaults.
  - Removed `CustomFuelCosts`.
- `ResourceLimiter::{instances,tables,memories}` now default to 10,000. [#2193]
  - `wasmi` and `wasmi_core` now export these defaults as `DEFAULT_{INSTANCE,TABLE,MEMORY}_LIMIT`.
- `ResourceLimiter::{memory,table}_grow_failed` now take their error by value. [#2194]
- `ResourceLimiter::{memory,table}_growing` are now also called when growing by 0. [#2196]
  - Returning `Ok(false)` denies growths by 0, too.
  - This mirrors Wasmtime and lets embedders observe every successful grow.
- `ResourceLimiter::{memory,table}_growing` now receive the index type's maximum as `maximum` if none is declared. [#2197]
  - `maximum` is now `None` only if the maximum does not fit into `usize`, instead of being clipped to `usize::MAX`.
  - This mirrors Wasmtime.
- The `ResourceLimiter` is now also told about growth past the index type's maximum. [#2199]
  - Such growth still fails, now calling `{memory,table}_grow_failed`, so `StoreLimits::trap_on_grow_failure` traps on it.
  - This mirrors Wasmtime.
- Bumped the minimum supported Rust version (MSRV) from Rust 1.86 to Rust 1.95.
  - PR to bump Rust 1.86 to Rust 1.93: [#2159]
  - PR to bump Rust 1.93 to Rust 1.95: [#2169]
- Improved execution performance of Wasm `i8x16.shuffle` and `i8x16.swizzle`.
  - `i8x16.shuffle` and `i8x16.swizzle` now use branchless implementations. [#2171]
  - `i8x16.shuffle` operators that move whole 32-bit or 64-bit lanes now use dedicated faster operators. [#2170]
  - Thanks to [9il](https://github.com/9il) for raising the issue and providing a benchmark! [#2168]
- Reduced the memory usage of `Module`s with active data segments by reserving the exact number of bytes needed. [#2174]
  - Thanks to [Alix ANNERAUD](https://github.com/AlixANNERAUD) for implementing the improvement!
- Reduced heap allocations and copying during Wasm module instantiation by initializing instance handles directly in their final buffer. [#2185]
  - Thanks to [Gabriel Nogueira](https://github.com/gabrielhnf) for implementing the improvement!
- Updated `wasm-tools` dependencies from v228 to v264. [#2161]
  - Validation is stricter, e.g. passive data segments and the data count section require `bulk-memory`
    and function bodies larger than 7,654,321 bytes are rejected.
  - Validation now accepts up to 100,000 tables per module, up from 100.
  - Follow-Ups:
    - Improved Wasm validation performance by no longer tracking control frames twice per function body. [#2178]
    - Function local declarations are now decoded once instead of twice. [#2163]
- Updated `wasi-common` and `wiggle` from v36 to v41, the last versions without Wasmtime dependencies. [#1977]

### Fixed

- Fixed the Wasmi C-API's `wasmi_config_compilation_mode_set` mixing up `WASMI_COMPILATION_MODE_LAZY` and `WASMI_COMPILATION_MODE_LAZY_TRANSLATION`. [#2173]
  - `wasmi_config_compilation_mode_set` now takes a `uint8_t`-sized `wasmi_compilation_mode_t` to match its Rust implementation.
- Fixed undefined behavior in `wasmi_ir`'s `Decode` impl for `[T; N]` if `T` has drop glue. [#2165]
  - Wasmi itself was not affected since all its decoded array items are `Copy`.
  - Thanks to [Kyuwon Cho](https://github.com/ChoKyuWon) for reporting the issue!
- Fixed a panic when a function body has operators after its final `end`. [#2161]
  - Thanks to [svailsa](https://github.com/svailsa) for reporting the bug!
- Fixed an abort instead of an out-of-memory error when padding encoded operators during translation fails to allocate. [#2176]
  - Thanks to [Alix ANNERAUD](https://github.com/AlixANNERAUD) for finding the issue!
- Fixed 32-bit memories with 1-byte pages being created or grown to `u32::MAX` bytes. [#2195]
  - At that size a successful `memory.grow` by 0 returned `-1`, the same value as a failed one.

### Internal

- Make use of Rust standard library APIs stabilized up to Rust 1.93. [#2167]
  - Wasm `select` execution handlers are now branchless via `core::hint::select_unpredictable`.

[#2195]: https://github.com/wasmi-labs/wasmi/pull/2195
[#2194]: https://github.com/wasmi-labs/wasmi/pull/2194
[#2193]: https://github.com/wasmi-labs/wasmi/pull/2193
[#2185]: https://github.com/wasmi-labs/wasmi/pull/2185
[#2191]: https://github.com/wasmi-labs/wasmi/pull/2191
[#2196]: https://github.com/wasmi-labs/wasmi/pull/2196
[#2197]: https://github.com/wasmi-labs/wasmi/pull/2197
[#2199]: https://github.com/wasmi-labs/wasmi/pull/2199
[#2180]: https://github.com/wasmi-labs/wasmi/pull/2180
[#1977]: https://github.com/wasmi-labs/wasmi/issues/1977
[#2184]: https://github.com/wasmi-labs/wasmi/pull/2184
[#2183]: https://github.com/wasmi-labs/wasmi/pull/2183
[#2159]: https://github.com/wasmi-labs/wasmi/pull/2159
[#2161]: https://github.com/wasmi-labs/wasmi/pull/2161
[#2178]: https://github.com/wasmi-labs/wasmi/pull/2178
[#2163]: https://github.com/wasmi-labs/wasmi/issues/2163
[#2165]: https://github.com/wasmi-labs/wasmi/issues/2165
[#2167]: https://github.com/wasmi-labs/wasmi/pull/2167
[#2168]: https://github.com/wasmi-labs/wasmi/pull/2168
[#2169]: https://github.com/wasmi-labs/wasmi/pull/2169
[#2170]: https://github.com/wasmi-labs/wasmi/pull/2170
[#2171]: https://github.com/wasmi-labs/wasmi/pull/2171
[#2172]: https://github.com/wasmi-labs/wasmi/pull/2172
[#2173]: https://github.com/wasmi-labs/wasmi/pull/2173
[#2174]: https://github.com/wasmi-labs/wasmi/pull/2174
[#2176]: https://github.com/wasmi-labs/wasmi/pull/2176

## `2.0.6` - 2026/12/11

### Added

- Added `ValType::matches` and `FuncType::matches` to check Wasm subtyping. [#2035]

### Fixed

- Fixed a crash in `Caller::get_export` on x86 when Wasmi is optimized but the embedder is built at `opt-level = 0`. [#2102]
  - Caused by an LLVM FastISel miscompilation, see [llvm/llvm-project#242844](https://github.com/llvm/llvm-project/issues/242844).
- The Wasmi C-API's `wasm_trap_origin` and `wasm_trap_trace` now return no frames. [#2140]
  - Previously, they aborted the process since Wasmi does not record stack traces.
- The Wasmi C-API's `wasm_memorytype_new` and `wasm_tabletype_new` now return `NULL` for invalid limits. [#2141]
  - Previously, they aborted the process, e.g. if the minimum exceeded the maximum.
- The Wasmi C-API now converts `externref` values to and from `wasm_val_t`. [#2142]
  - Previously, any `externref` passed through `wasm_func_call`, `wasm_global_get` or host functions aborted the process.
  - Thanks to [Dickson Wu](https://github.com/DicksonWu654) (SEAL & CertiK) for reporting the issue and proposing a fix!
- Resumable calls are now resumable when lazily compiling a called function runs out of fuel. [#2156]
  - Previously, they returned an error instead of `ResumableCall::OutOfFuel`.
  - Non-resumable calls now trap with `TrapCode::OutOfFuel` in this case, as on any other out of fuel.
  - Thanks to [Alix ANNERAUD](https://github.com/AlixANNERAUD) for their work on and design of previous solutions! [#2055]

### Internal

- Added `br_i{32,64}[_not]_eq_{s,r}z` ops that branch on zero without decoding an immediate `0`. [#2026]
  - Used for `br_if` and `if` conditions as well as fused `eqz` and `ne 0` comparisons.
- `no_std` builds now use `core`'s `f32`/`f64` `abs` and `copysign` instead of `libm`. [#2148]
- Updated the `criterion` benchmark dependency from `0.5` to `0.8`. [#2151]
  - Results are not comparable to those of benchmarks run with `criterion` `0.5`.

[#2026]: https://github.com/wasmi-labs/wasmi/pull/2026
[#2035]: https://github.com/wasmi-labs/wasmi/pull/2035
[#2055]: https://github.com/wasmi-labs/wasmi/pull/2055
[#2102]: https://github.com/wasmi-labs/wasmi/pull/2102
[#2140]: https://github.com/wasmi-labs/wasmi/pull/2140
[#2141]: https://github.com/wasmi-labs/wasmi/pull/2141
[#2142]: https://github.com/wasmi-labs/wasmi/pull/2142
[#2148]: https://github.com/wasmi-labs/wasmi/pull/2148
[#2151]: https://github.com/wasmi-labs/wasmi/pull/2151
[#2156]: https://github.com/wasmi-labs/wasmi/pull/2156

## `2.0.5` - 2026/12/02

### Fixed

- Evaluating or dropping deeply nested constant expressions no longer overflows the native stack. [#2133]
  - This is a side effect of the `ConstExpr` redesign below.
  - Previously, deep `extended-const` expressions aborted the process, even when only dropping their `Module`.
  - Thanks to [Dickson Wu](https://github.com/DicksonWu654) (SEAL & CertiK) for reporting the issue and proposing a fix!
- Translating `global.get` of an immutable global no longer re-evaluates its initializer. [#2134]
  - Previously, translation time grew with the initializer's length times the number of `global.get`s reading it.
  - Only single-operator initializers are inlined now. Toolchains already fold constant initializers.
- `Func::new` and `Linker::func_new` now panic for function types with `v128` without the `simd` crate feature. [#2137]
  - Previously, calling such a host function via `Func::call` allowed to write past the end of the value stack in some cases.
  - Thanks to [tcp-raw](https://github.com/tcp-raw) for reporting the issue!
- Formatting an `Engine` or `Store` via `Debug` no longer races with concurrent lazy compilation. [#2138]
  - Previously, this caused a data race and use-after-free on a function's uncompiled data.
  - Thanks to [tcp-raw](https://github.com/tcp-raw) for reporting the issue!

### Internal

- Redesigned `ConstExpr` as a flat postfix list of operators evaluated by the new `ConstExprEvaluator`. [#2133]
  - Single-operator expressions, the common case, require no heap allocation.
  - Evaluation is untyped and reuses its stack across instantiation.

[#2133]: https://github.com/wasmi-labs/wasmi/pull/2133
[#2134]: https://github.com/wasmi-labs/wasmi/pull/2134
[#2137]: https://github.com/wasmi-labs/wasmi/pull/2137
[#2138]: https://github.com/wasmi-labs/wasmi/pull/2138

## `2.0.4` - 2026-11-28

### Fixed

- Instantiation now checks that an active element segment fits its table before evaluating its items. [#2129]
  - Thanks to [SRLabs](https://srlabs.de/) for reporting the issue!
- Element segments of function indices now use 4 bytes per item instead of 24 bytes. [#2130]
  - This avoids blow-ups of memory usage when instantiating certain WebAssembly modules.
  - Thanks to [SRLabs](https://srlabs.de/) for reporting the issue!

[#2129]: https://github.com/wasmi-labs/wasmi/pull/2129
[#2130]: https://github.com/wasmi-labs/wasmi/pull/2130

## `2.0.3` - 2026-11-24

### Fixes

- Fix memory-unsafe execution of `v128.store8_lane` and `v128.store16_lane` when `simd` is enabled without `memory64`. [#2126]
  - Thanks to [neit-16](https://github.com/neit-16) for reporting the bug and proposing a fix!

### Changed

- `TrapCode` errors no longer allocate. [#2125]
  - An `Error` carrying only a `TrapCode` now points to a `static` `ErrorKind`.
  - Thanks to [moroznah](https://github.com/moroznah) for filing this feature request in [#2069]!

### Internal

- Added `wasmi_core::for_each_trap_code!` to generate code for all `TrapCode` variants. [#2124]

[#2069]: https://github.com/wasmi-labs/wasmi/issues/2069
[#2124]: https://github.com/wasmi-labs/wasmi/pull/2124
[#2125]: https://github.com/wasmi-labs/wasmi/pull/2125
[#2126]: https://github.com/wasmi-labs/wasmi/pull/2126

## `2.0.2` - 2026-11-19

### Fixes

- Fix a miscompilation of multi-value `br_table` with equal-height targets whose branch values sit above another operand. [#2106]
  - Thanks to [Sharadhi V](https://github.com/Sharadhi-v98) for reporting and fixing the bug!
  - Thanks to [SRLabs](https://srlabs.de/) for independently also reporting the bug!
- Fix a miscompilation of `if` blocks with parameters whose `then` block writes a local. [#2108]
  - Thanks to [SRLabs](https://srlabs.de/) for reporting the bug!
- Fix a miscompilation of `loop` blocks with parameters that overwrote a preceding `local.tee` result. [#2109]
  - Thanks to [SRLabs](https://srlabs.de/) for reporting the bug!
- Fix resuming a host trap of a tail called host function writing the host results into the wrong caller slots. [#2110]
  - Thanks to [Dickson Wu](https://github.com/DicksonWu654) for reporting the bug!
  - Thanks to [Sharadhi V](https://github.com/Sharadhi-v98) for independently also reporting the bug in [#2107]!
- Fix a segfault after tail calling a host function without parameters and results. [#2099]
  - Thanks to [Sharadhi V](https://github.com/Sharadhi-v98) for reporting and fixing the bug!
- Fix a use-after-free when resuming a `TypedResumableCallOutOfFuel` on a `Store` that did not start it. [#2103]
  - Resuming on a different `Store` now panics for all resumable call kinds.
  - Thanks to [Sharadhi V](https://github.com/Sharadhi-v98) for reporting and fixing the bug!
- Fix a CLI panic when printing non-`null` `funcref` or `externref` results. [#2116]
  - Thanks to [SRLabs](https://srlabs.de/) for reporting the bug!
- Fix `call_indirect` signature check bypasses and use-after-frees when instantiating a `Module` compiled by another `Engine` than the `Store`'s. [#2113]
  - Instantiating such a `Module` now panics.
  - Thanks to [Sharadhi V](https://github.com/Sharadhi-v98) for reporting and fixing the bug!
- Fix creating 64-bit tables with a maximum size above `usize::MAX` on 32-bit hosts. [#2112]
  - Deprecated `TableError::MaximumSizeOverflow` and `MemoryError::MaximumSizeOverflow` since they are no longer returned.
  - Thanks to [0z5a](https://github.com/0z5a) for fixing the bug!

### Internal

- Add [`AGENTS.md`](AGENTS.md) with guidance for AI coding agents. [#2119]

[#2099]: https://github.com/wasmi-labs/wasmi/pull/2099
[#2103]: https://github.com/wasmi-labs/wasmi/pull/2103
[#2106]: https://github.com/wasmi-labs/wasmi/pull/2106
[#2107]: https://github.com/wasmi-labs/wasmi/pull/2107
[#2108]: https://github.com/wasmi-labs/wasmi/pull/2108
[#2109]: https://github.com/wasmi-labs/wasmi/pull/2109
[#2110]: https://github.com/wasmi-labs/wasmi/pull/2110
[#2112]: https://github.com/wasmi-labs/wasmi/pull/2112
[#2113]: https://github.com/wasmi-labs/wasmi/pull/2113
[#2116]: https://github.com/wasmi-labs/wasmi/pull/2116
[#2119]: https://github.com/wasmi-labs/wasmi/pull/2119

## `2.0.1` - 2026-11-18

### Added

- The `unstable` crate feature now uses Rust's unstable `rust-preserve-none` ABI for execution handlers. [#2036]
  - Takes effect on `x86_64` and `aarch64` targets; other targets fall back to the Rust ABI.
  - Thanks to [Noa](https://github.com/coolreader18) for implementing it!

### Fixes

- Removes stack frames for `{memory,table}.grow` execution handlers. [#2066]
  - This fixes a bug that could lead to a stackoverflow with certain Wasm inputs.
  - Thanks to [Jack Dishman](https://github.com/jackdishman) for reporting the bug!
- Improves performance and memory consumption of instantiating linear memories in some cases. [#2064]
  - Thanks to [Bruno Bowden](https://github.com/brunobowden) for reporting this performance issue!
- Fix a divide-by-zero issue in `enforce_limits` for some malformed Wasm inputs. [#2068]
  - Thanks to [Jack Dishman](https://github.com/jackdishman) for reporting the bug!
- Fuel metering now charges for zero-initializing non-parameter function locals. [#2041]
  - Costs 1 fuel per 8 Wasm locals, rounded up.
  - Thanks to [Peng Wang](https://github.com/pwang200) for reporting and fixing the issue!
- Fix a bug where functions escaping a failed instantiation could access a partially initialized instance. [#2076]
  - Thanks to [Jeremy Spence](https://github.com/JeremySpence272) for reporting the bug!
- Fix `select` fused with a zero test (e.g. `x != 0`) of a slot operand. [#2048]
  - Thanks to [Szymon Teżewski](https://github.com/jasisz) for reporting the bug.
  - Thanks to [Sébastien Celles](https://github.com/s-celles) for fixing the bug.
- `auto-dispatch` now falls back to portable dispatch if `debug-assertions` are enabled. [#2050]
  - This fixes a stackoverflow in optimized debug builds using `[profile.dev.package.wasmi] opt-level = 3`.
  - Requires Cargo 1.93 or newer and only detects `debug-assertions` set via Cargo profiles, not via `RUSTFLAGS`.
  - Thanks to [soraxa-dev](https://github.com/soraxa-dev) for reporting the bug!
  - Thanks to [Kansuke Habano](https://github.com/habakan) for fixing the bug!
- Fix a translation panic for stores whose address and value alias the same register. [#2098]
  - Only affected stores that cannot use the `(memory 0)` fast path, e.g. offsets above `u16::MAX`.
  - Thanks to Sven Kubisch for reporting the bug!
- Fix a panic when growing a `memory64` declared with the largest allowed maximum size. [#2053]
  - This also fixes `memory.grow` being wrongly denied by `StoreLimits` on 32-bit hosts due to a truncated maximum size.
  - Thanks to [Sharadhi V](https://github.com/Sharadhi-v98) for reporting and fixing the bug!
- Fix a panic when `memory.grow` exceeds the capacity of a `Memory::new_static` buffer. [#2086]
- Fix an off-by-one allowing 32-bit memories with 1-byte pages to have `2^32` pages. [#2087]
- Fix a miscompilation where a `local.set` in a branch of a `block`, `loop` or `if` with parameters could clobber an earlier `local.get` of the same local. [#2088]
  - Thanks to [Doron Somech](https://github.com/somdoron) for reporting the bug!
- Fix a use-after-free when `memory.grow` grows `(memory 0)` through another memory index aliasing it. [#2051]
  - This could happen if the same linear memory is imported more than once.
  - Thanks to [Sharadhi V](https://github.com/Sharadhi-v98) for reporting and fixing the bug!
- Fix a Stacked/Tree Borrows violation of the cached `(memory 0)` pointer. [#2090]
  - Thanks to [Xiaotian Zhou](https://github.com/zhouxt1) for reporting the bug!
- `Memory::new`, `Memory::new_static` and `Table::new` now respect `ResourceLimiter::{memories,tables}`. [#2091]
  - Previously, host-created memories and tables could exceed these limits, failing later instantiations instead.
- Fix resumable calls running out of fuel in `table.grow` resuming at the wrong instruction. [#2056]
  - This re-executed already executed code, e.g. global or memory stores and host calls.
  - Thanks to [Sharadhi V](https://github.com/Sharadhi-v98) for reporting and fixing the bug!
- Add the missing `wasmi_error_message` definition to the Wasmi C-API. [#2092]
  - Thanks to [Kevin Jones](https://github.com/KevinJones) for reporting the bug!
- Fix `prefix-symbols` affecting Wasmi C-API `wasmi_*` functions; only `wasm_*` functions are prefixed now. [#2094]
  - This mangled `wasmi_error_new`, `wasmi_error_delete` and `wasmi_store_delete`.
- Fix instantiation counting imported memories and tables against `ResourceLimiter::{memories,tables}`. [#2083]
  - Only the memories and tables a module defines are counted now.
  - Thanks to [Anthony Menghi](https://github.com/antocreadev) for reporting and fixing the bug!
- Re-export `LimiterError` in `wasmi::errors` so that `ResourceLimiter` can be implemented without depending on `wasmi_core`. [#2082]
  - Thanks to [Anthony Menghi](https://github.com/antocreadev) for reporting and fixing the issue!
- Fix `memory.grow` past the declared maximum bypassing the `ResourceLimiter`. [#2084]
  - With `StoreLimitsBuilder::trap_on_grow_failure(true)` this now traps instead of returning `-1`, as for tables.
  - Thanks to [Anthony Menghi](https://github.com/antocreadev) for reporting and fixing the bug!

[#2036]: https://github.com/wasmi-labs/wasmi/pull/2036
[#2041]: https://github.com/wasmi-labs/wasmi/pull/2041
[#2048]: https://github.com/wasmi-labs/wasmi/pull/2048
[#2050]: https://github.com/wasmi-labs/wasmi/pull/2050
[#2051]: https://github.com/wasmi-labs/wasmi/pull/2051
[#2053]: https://github.com/wasmi-labs/wasmi/pull/2053
[#2056]: https://github.com/wasmi-labs/wasmi/pull/2056
[#2064]: https://github.com/wasmi-labs/wasmi/pull/2064
[#2066]: https://github.com/wasmi-labs/wasmi/pull/2066
[#2068]: https://github.com/wasmi-labs/wasmi/pull/2068
[#2076]: https://github.com/wasmi-labs/wasmi/pull/2076
[#2082]: https://github.com/wasmi-labs/wasmi/pull/2082
[#2083]: https://github.com/wasmi-labs/wasmi/pull/2083
[#2084]: https://github.com/wasmi-labs/wasmi/pull/2084
[#2086]: https://github.com/wasmi-labs/wasmi/pull/2086
[#2087]: https://github.com/wasmi-labs/wasmi/pull/2087
[#2088]: https://github.com/wasmi-labs/wasmi/pull/2088
[#2090]: https://github.com/wasmi-labs/wasmi/pull/2090
[#2091]: https://github.com/wasmi-labs/wasmi/pull/2091
[#2092]: https://github.com/wasmi-labs/wasmi/pull/2092
[#2094]: https://github.com/wasmi-labs/wasmi/pull/2094
[#2098]: https://github.com/wasmi-labs/wasmi/pull/2098

## `2.0.0` - 2026-09-01

Upgrading from Wasmi `1.x`? Please refer to the
[Wasmi v1 to v2 migration guide](./docs/migration-v1-to-v2.md)
which lists all the changes that require action from users.

Wasmi `2.0.0` includes all changes of the `2.0.0-beta.0` up to `2.0.0-beta.10` releases.
Since those are far too many to repeat here, this entry only lists the highlights.
For the complete, PR-by-PR record please refer to the respective beta release entries:

- [Wasmi v2.0.0-beta.10]
- [Wasmi v2.0.0-beta.9]
- [Wasmi v2.0.0-beta.8]
- [Wasmi v2.0.0-beta.7]
- [Wasmi v2.0.0-beta.6]
- [Wasmi v2.0.0-beta.5]
- [Wasmi v2.0.0-beta.4]
- [Wasmi v2.0.0-beta.3]
- [Wasmi v2.0.0-beta.2]
- [Wasmi v2.0.0-beta.1]
- [Wasmi v2.0.0-beta.0]

### Highlights

#### A completely new interpreter core

- Wasmi has an entirely new internal IR and executor. 🚀 [#1655]
  - Benchmarks conclude that Wasmi v2.0 is geomean roughly 2.2x faster than Wasmi v1.0.
- Wasmi IR operators now store their results in **accumulator registers**, the same
  interpreter architecture used by the fastest Wasm interpreters, Wasm3 and Stitch.
  - PRs: [#1827] [#1855]
  - Benchmarks concluded that Wasmi is on par and sometimes even exceeds performance
    of its competition now.
- Wasmi's executor now uses fixed 64-bit cells. [#1755]
  - Enabling the `simd` crate feature no longer affects memory consumption or
    execution performance of non-`simd` Wasm code.
- Operator dispatch is tail-call based on targets that are known to support it and
  falls back to the portable (loop-based) dispatch automatically via the new
  default-enabled `auto-dispatch` crate feature. [#1968]
- Re-designed `CodeMap` to be lock-free and append-only significantly improving Wasm to Wasm call performance.
  - PRs: [#1898] [#1893]
- A new `InstanceEntity` layout plus caching greatly improved access to all instance related
  data, namely `Func`, `Global`, `Memory`, `Table`, `Data` and `Elem`.
  - PRs: [#1940] [#1996] [#1997]
  - Despite Wasmi's module independent bytecode, instance access is now as efficient as in
    Wasm3's or Stitch'es executors with their instance-related bytecodes.
  - The `count/globals` benchmark improved by a whopping ~35%.
  - `wasmi::Table` elements shrank from 64-bit (or even 128-bit with the `simd` crate feature
    enabled) to flat 32-bit references, shrinking Wasm tables by a factor of 2-4x.
    - PRs: [#1747] [#1776]

#### Binary artifact size

- Added a new `validate` crate feature that controls whether Wasmi supports Wasm validation. [#1902]
  - Users who have full control over the Wasm inputs to Wasmi can reduce binary artifact
    sizes by ~200-300kB by disabling it.
- Support for `memory64` is now optional via the `memory64` crate feature. [#1934]
- Richer `Op` debug output moved behind a new, default-disabled `debug` crate feature and
  generic monomorphization in translation was replaced by explicit V-Tables.
  - PRs: [#1959] [#1961] [#1960]

#### Fuel metering

- Wasmi's fuel metering is now stable: it is tied to the input Wasm bytecode instead of
  Wasmi's internal bytecode. [#2013]
  - While less precise, it stays relatively stable and is the same technique
    that is also used in Wasmtime.
- Fuel costs can now be customized via the new `Config::operator_cost` and
  `Config::fuel_cost` APIs. [#2025]

#### Crate Features & configuration

- Added support for the Wasm deterministic profile via the new `deterministic` crate feature. [#1947]
- Added a `Config` option to disallow running the `start` function of Wasm modules. [#1985]
- Added a new `libm` crate feature to enforce `libm` usage. [#1860]
- Added a new `unstable` crate feature which enables Rust's unstable `become` keyword to
  enforce tail calls in Wasmi's operator dispatch on nightly Rust. [#1825]
- Added richer error information to Wasm module instantiation errors. [#1962] [#1963]
- The Wasmi C-API now forwards most crate features exposed by `wasmi`, including
  `portable-dispatch`, and properly supports `no_std`.
  - PRs: [#1951] [#1950] [#1915]

#### CLI

- The Wasmi CLI command has been renamed from `wasmi_cli` to just `wasmi` and, similar to
  Wasmtime's CLI, now features the `run` and `wast` sub-commands. [#1798] [#1799]
- Added new `wasmi_cli` crate features: `wasi`, `wast`, `run`, `portable-dispatch`
  and `indirect-dispatch`.
  - PRs: [#1784] [#1787] [#1788]

[Wasmi v2.0.0-beta.10]: #200-beta10---2026-08-10
[Wasmi v2.0.0-beta.9]: #200-beta9---2026-07-29
[Wasmi v2.0.0-beta.8]: #200-beta8---2026-07-27
[Wasmi v2.0.0-beta.7]: #200-beta7---2026-07-09
[Wasmi v2.0.0-beta.6]: #200-beta6---2026-07-08
[Wasmi v2.0.0-beta.5]: #200-beta5---2026-07-06
[Wasmi v2.0.0-beta.4]: #200-beta4---2026-07-01
[Wasmi v2.0.0-beta.3]: #200-beta3---2026-06-22
[Wasmi v2.0.0-beta.2]: #200-beta2---2026-03-03
[Wasmi v2.0.0-beta.1]: #200-beta1---2026-02-19
[Wasmi v2.0.0-beta.0]: #200-beta0---2026-02-18
[#1655]: https://github.com/wasmi-labs/wasmi/pull/1655
[#1747]: https://github.com/wasmi-labs/wasmi/issues/1747
[#1755]: https://github.com/wasmi-labs/wasmi/pull/1755
[#1776]: https://github.com/wasmi-labs/wasmi/pull/1776
[#1784]: https://github.com/wasmi-labs/wasmi/pull/1784
[#1787]: https://github.com/wasmi-labs/wasmi/pull/1787
[#1788]: https://github.com/wasmi-labs/wasmi/pull/1788
[#1798]: https://github.com/wasmi-labs/wasmi/pull/1798
[#1799]: https://github.com/wasmi-labs/wasmi/pull/1799
[#1825]: https://github.com/wasmi-labs/wasmi/pull/1825
[#1827]: https://github.com/wasmi-labs/wasmi/pull/1827
[#1855]: https://github.com/wasmi-labs/wasmi/pull/1855
[#1860]: https://github.com/wasmi-labs/wasmi/pull/1860
[#1893]: https://github.com/wasmi-labs/wasmi/pull/1893
[#1898]: https://github.com/wasmi-labs/wasmi/pull/1898
[#1902]: https://github.com/wasmi-labs/wasmi/pull/1902
[#1915]: https://github.com/wasmi-labs/wasmi/pull/1915
[#1934]: https://github.com/wasmi-labs/wasmi/pull/1934
[#1940]: https://github.com/wasmi-labs/wasmi/issues/1940
[#1947]: https://github.com/wasmi-labs/wasmi/pull/1947
[#1950]: https://github.com/wasmi-labs/wasmi/pull/1950
[#1951]: https://github.com/wasmi-labs/wasmi/pull/1951
[#1959]: https://github.com/wasmi-labs/wasmi/pull/1959
[#1960]: https://github.com/wasmi-labs/wasmi/pull/1960
[#1961]: https://github.com/wasmi-labs/wasmi/pull/1961
[#1962]: https://github.com/wasmi-labs/wasmi/pull/1962
[#1963]: https://github.com/wasmi-labs/wasmi/pull/1963
[#1968]: https://github.com/wasmi-labs/wasmi/pull/1968
[#1985]: https://github.com/wasmi-labs/wasmi/pull/1985
[#1996]: https://github.com/wasmi-labs/wasmi/pull/1996
[#1997]: https://github.com/wasmi-labs/wasmi/pull/1997
[#2013]: https://github.com/wasmi-labs/wasmi/pull/2013
[#2025]: https://github.com/wasmi-labs/wasmi/pull/2025

## `2.0.0-beta.10` - 2026-08-10

### Added

- Added way to customize dynamic fuel metering. [#2025]
- Added stable fuel metering. [#2013]
  - This replaces Wasmi's old fuel metering that was tied to its internal bytecode.
  - The new stable fuel metering is tied to the input Wasm bytecode instead.
  - While less precise, it has the big advantages that it stays relatively stable
    and that it is the same technique that is also used in Wasmtime. 
- Added more optimizations to make Wasmi execute even faster:
  - Massively improve performance across the board with fix that improves branch prediction. [#2027]
  - Re-use `sp` in Wasm calls. [#2014]
    - This improves performance of host calls primarily.
  - Add `InstanceEntity` pointer to `WasmFuncEntity`. [#2018]
    - This improves performance of `call_indirect` and `call_imported`.
  - Add special `call_indirect` operator variants for `(table 0)`. [#2019]
    - This is very beneficial since more `call_indirect` operators work on `(table 0)`.
  - Reduce tons of unnecessary indirections in Wasmi's executor:
    - PRs: [#2023], [#2015], [#2020], [#2022], [#2024]

### Internal

- Add new `sort-dyn` benchmark test case to test `call_indirect` performance. [#2017]
- Simplify Wasmi users README listing. [#2021]

[#2013]: https://github.com/wasmi-labs/wasmi/pull/2013
[#2014]: https://github.com/wasmi-labs/wasmi/pull/2014
[#2015]: https://github.com/wasmi-labs/wasmi/pull/2015
[#2017]: https://github.com/wasmi-labs/wasmi/pull/2017
[#2018]: https://github.com/wasmi-labs/wasmi/pull/2018
[#2019]: https://github.com/wasmi-labs/wasmi/pull/2019
[#2020]: https://github.com/wasmi-labs/wasmi/pull/2020
[#2021]: https://github.com/wasmi-labs/wasmi/pull/2021
[#2022]: https://github.com/wasmi-labs/wasmi/pull/2022
[#2023]: https://github.com/wasmi-labs/wasmi/pull/2023
[#2024]: https://github.com/wasmi-labs/wasmi/pull/2024
[#2025]: https://github.com/wasmi-labs/wasmi/pull/2025
[#2027]: https://github.com/wasmi-labs/wasmi/pull/2027

## `2.0.0-beta.9` - 2026-07-29

### Internal

- Add `inline` annotations to prevent spilling in some execution handlers.
  - PRs: [#2008] [#2009]
- Simplify fetching memory bytes in the executor. [#2010]
  - This improves codegen for some `load` and `store` execution handlers.
- Make the `Inst` type wrap usize on platforms with enough GPRs. [#2011]
  - This improves performance on platforms such as `aarch64` (a.k.a Apple Silicon).

[#2008]: https://github.com/wasmi-labs/wasmi/pull/2008
[#2009]: https://github.com/wasmi-labs/wasmi/pull/2009
[#2010]: https://github.com/wasmi-labs/wasmi/pull/2010
[#2011]: https://github.com/wasmi-labs/wasmi/pull/2011

## `2.0.0-beta.8` - 2026-07-27

### Added

- Added `Config` option to disallow running the `start` function of Wasm modules. [#1985]
- Added some more optimizations to Wasmi:
  - Greatly improved speed for accessing instance related objects in the executor. [#1940]
    - This optimization builds on a new improved internal Wasm instance layout + caching.
  - Improve performance of `call_imported` and `call_indirect` via caching. [#1996]
  - Improve performance for accessing instance related objects on 32-bit platforms. [#1997]
  - Resolve deduplicated function types at translation time to improve `call_indirect` performance. [#2006]
  - All in all the `count/globals` benchmark saw a whopping ~35% improvement in performance.
    - Despite Wasmi's module related bytecode, instance access is now as efficient as in Wasm3's
      or Stitch'es executors with their instance-related bytecodes.

### Fixed

- Fix potential memory invadliation bug when tail calling host functions. [#1999]

### Internal

- Added benchmark to test `call_indirect` performance. [#1993]
- Added benchmark to test `call_imported` performance for non-host calls. [#1994]
- Added `Stable{Arena,Vec}` to `wasmi_collections`. [#1987]
  - These new collections are similar to `Arena` and `Vec` respectively
    but with stable internal pointers to their contained items.
  - These collections were required to implement [#1940].

[#1940]: https://github.com/wasmi-labs/wasmi/issues/1940
[#1985]: https://github.com/wasmi-labs/wasmi/pull/1985
[#1993]: https://github.com/wasmi-labs/wasmi/pull/1993
[#1994]: https://github.com/wasmi-labs/wasmi/pull/1994
[#1996]: https://github.com/wasmi-labs/wasmi/pull/1996
[#1997]: https://github.com/wasmi-labs/wasmi/pull/1997
[#1999]: https://github.com/wasmi-labs/wasmi/pull/1999
[#2006]: https://github.com/wasmi-labs/wasmi/pull/2006
[#1987]: https://github.com/wasmi-labs/wasmi/pull/1987

## `2.0.0-beta.7` - 2026-07-09

### Fixed

- Fixed an issue that `cmp+branch` fusions were not applied in all valid cases. [#1975]

[#1975]: https://github.com/wasmi-labs/wasmi/pull/1975

## `2.0.0-beta.6` - 2026-07-08

### Added

- Added a new default-enabled `auto-dispatch` crate feature. [#1968]
  - When enabled, Wasmi automatically uses its faster tail-call based dispatch only on
    targets that are known to support LLVM tail calls and that are compiled with an
    optimizing `opt-level`, and otherwise falls back to the portable (loop-based) dispatch
    scheme automatically.
  - Enabling the `portable-dispatch` feature still takes precedence over `auto-dispatch`.
  - Feature added to the `wasmi`, `wasmi_cli`, `wasmi_c_api` and `wasmi_c_api_impl` crates.

### Fixed

- Fixed a bug that incorrectly pushed multiple results in unfused SIMD `load` operator translation. [#1969]
- Fixed a bug in `fabs` + `fneg` fused translation. [#1970]
- Fixed a bug that some SIMD `load` operators did not properly preserve a previous accumulator. [#1971]
- Fixed a bug in `multi-value` Wasm `br_table` translation. [#1972]
- Fixed reachability of a `debug_assert` in `fuse_cmp_branch`. [#1973]

[#1968]: https://github.com/wasmi-labs/wasmi/pull/1968
[#1969]: https://github.com/wasmi-labs/wasmi/pull/1969
[#1970]: https://github.com/wasmi-labs/wasmi/pull/1970
[#1971]: https://github.com/wasmi-labs/wasmi/pull/1971
[#1972]: https://github.com/wasmi-labs/wasmi/pull/1972
[#1973]: https://github.com/wasmi-labs/wasmi/pull/1973

## `2.0.0-beta.5` - 2026-07-06

### Added

- Reduced Wasmi's binary artifact size with some new features and tweaks:
  - Minor tweaks: [#1960]
  - Added a new `debug` crate feature to Wasmi. [#1959]
    - This is useful if richer debug messages are required.
    - Disabled by default to reduce Wasmi's binary artifact size by default.
  - Replace generic monomorphization with explicit V-Tables in translation. [#1961]
- Added fused `load`+`copy_sr` operators. [#1955]
  - These improve performance by up to 10% according to some benchmark test cases.
- Added richer error information to Wasm module instantiation errors. [#1962] + [#1963]
  - Thanks to [kajacx](https://github.com/kajacx) for the improvement!

### Fixed

- Fixed a `u64` overflow when sizing a 64-bit memory's maximum during translation. [#1964]
  - A `memory64` declared with the largest allowed maximum (`2^48` pages) turned every
    non-zero constant load/store address into an unconditional `MemoryOutOfBounds` trap.
  - Thanks to [aizu-m](https://github.com/aizu-m) for the fix!
- Fixed mismatched `load_extend` translation and execution. [#1958]
  - Funnily this was mismatched on both translation and execution which caused this
    to slip under the CI's radar as the double breakage caused this to behave as intended.

### Changed

- Lower some `v128_load{32,64}_lane` operators to `extract_lane` + `scalar.store` operators. [#1966]

### Internal

- Clean-up execution handlers with the new `Args` utility type. [#1956]

[#1955]: https://github.com/wasmi-labs/wasmi/pull/1955
[#1956]: https://github.com/wasmi-labs/wasmi/pull/1956
[#1958]: https://github.com/wasmi-labs/wasmi/pull/1958
[#1959]: https://github.com/wasmi-labs/wasmi/pull/1959
[#1960]: https://github.com/wasmi-labs/wasmi/pull/1960
[#1961]: https://github.com/wasmi-labs/wasmi/pull/1961
[#1962]: https://github.com/wasmi-labs/wasmi/pull/1962
[#1963]: https://github.com/wasmi-labs/wasmi/pull/1963
[#1964]: https://github.com/wasmi-labs/wasmi/pull/1964
[#1966]: https://github.com/wasmi-labs/wasmi/pull/1966

## `2.0.0-beta.4` - 2026-07-01

### Added

- Added support for the Wasm deterministic profile. [#1947]
  - Enable Wasm deterministic profile by enabling the new `deterministic` crate feature.
- Added support to enable or disable `memory64` support. [#1934]
  - Disabling `memory64` slightly reduces the artifact binary size
    and may improve execution performance, especially on embedded targets.
- Added the `portable-dispatch` crate feature to the Wasmi C-API. [#1950]
  - The `wasmi_c_api_impl` (and `wasmi_c_api`) crates now forward a `portable-dispatch`
    feature to the underlying `wasmi` crate, so C-API users can opt into the portable
    (loop-based) operator dispatch that does not rely on tail calls.
  - This automatically enables the `portable-dispatch` feature for `CMAKE_BUILD_TYPE=Debug`.
- Added more optimizations and improvements for the Wasmi IR and codegen:
  - Added `fcopysign` lowerings to `fabs` and `fnabs`. [#1917]
  - Emit better optimized copy operators in more places. [#1924]
  - Added highly specialized and optimized `u64_copy_sNsM` operators. [#1935]
  - Improved `multi-value` return codegen. [#1944]
  - Unify Wasmi IR `return` operators. [#1948]
- Expanded the configurable crate features of the Wasmi C-API. [#1951]
  - The `wasmi_c_api_impl` and `wasmi_c_api` crates now forward most features exposed by `wasmi`.
  - Fixed a bug that the `std` feature was not forwarded to `wasmi`.

### Fixed

- Fixed a stackoverflow issue when compiling Wasmi without `portable-dispatch`. [#1942]
  - Previously Wasmi was required to be compiled with at least `opt-level = 3` and `codegen-units = 1`
    to avoid the stackoverflow issue.
  - With this update a mere `opt-level = 2` is enough to make LLVM generate the tail-call dispatch
    for all but `memory.grow` and `table.grow` operators.
  - Users who want tail calls even for those 2 remaining operators can compile Wasmi with a `nightly`
    toolchain and use the `unstable` crate feature to make Wasmi use Rust's unstable `become` keyword.
- Fixed a bug that caused Wasmi's compile-time to explode when using `indirect-dispatch`. [#1939]
  - Users were able to circumvent this LLVM codegen bug by using `llvm-args=--switch-to-lookup=true`.
    However, with this fix, that is no longer needed and Wasmi compile-times are back to normal again.
  - This bug also negatively affected the execution performance of Wasmi which is fixed as well.
- Fixed an incorrect macOS linker flag in the C-API CMake build. [#1952]
  - Shared-library builds added a Linux-only `$ORIGIN` rpath on macOS, which `dyld` does not expand.
    It is now omitted on macOS (matching Wasmtime). Consumers of the shared `libwasmi.dylib` on
    macOS should add their own rpath (e.g. `-Wl,-rpath,@loader_path`) to locate it at runtime.
- Fixed Wasmi C-API `no_std` support. [#1915]
- Fixed a bug in the lowering of `isub` with immediate `rhs` to `iadd`. [#1914]

### Internal

- Strengthened the CI guard for tail-call operator dispatch. [#1942]
  - The tail-call CI job now runs the entire `wasmi_wast` suite (not just the call tests) on the
    non-`portable-dispatch` path at `codegen-units > 1`, plus a new `wasmi_torture` test that loops
    every Wasm operator category under a small `RUST_MIN_STACK` so any handler that stops tail-calling
    overflows the native stack and fails CI.
- The `wasmi_wast` test runner verifies NaN canonicalization when built with the `deterministic` feature. [#1947]
  - This requires `nan:arithmetic` results to match the canonical NaN.
- Simplify SIMD specific load operator IR and translation. [#1922]
- Remove `copy_span` operators from Wasmi IR. [#1929]
  - Now all copies are always copying single values.
  - Benchmarks showed that this is actually executing faster.
- Add `cfg`-guard badges to docs rendered at `docs.rs`. [#1913]
- Update the `nightly` Rust toolchain used for the Wasmi CI. [#1936]

[#1952]: https://github.com/wasmi-labs/wasmi/pull/1952
[#1950]: https://github.com/wasmi-labs/wasmi/pull/1950
[#1946]: https://github.com/wasmi-labs/wasmi/pull/1946
[#1947]: https://github.com/wasmi-labs/wasmi/pull/1947
[#1951]: https://github.com/wasmi-labs/wasmi/pull/1951
[#1913]: https://github.com/wasmi-labs/wasmi/pull/1913
[#1914]: https://github.com/wasmi-labs/wasmi/pull/1914
[#1915]: https://github.com/wasmi-labs/wasmi/pull/1915
[#1917]: https://github.com/wasmi-labs/wasmi/pull/1917
[#1922]: https://github.com/wasmi-labs/wasmi/pull/1922
[#1924]: https://github.com/wasmi-labs/wasmi/pull/1924
[#1929]: https://github.com/wasmi-labs/wasmi/pull/1929
[#1934]: https://github.com/wasmi-labs/wasmi/pull/1934
[#1935]: https://github.com/wasmi-labs/wasmi/pull/1935
[#1936]: https://github.com/wasmi-labs/wasmi/pull/1936
[#1939]: https://github.com/wasmi-labs/wasmi/pull/1939
[#1944]: https://github.com/wasmi-labs/wasmi/pull/1944
[#1948]: https://github.com/wasmi-labs/wasmi/pull/1948

## `2.0.0-beta.3` - 2026-06-22

### Added

- Added a new `validate` crate feature to `wasmi` and `wasmi_cli` crates. 🚀
  - This feature controls whether Wasmi support Wasm validation.
  - The feature is enabled by default with `--no-default-features`.
  - Users who have full control over the Wasm inputs to Wasmi may
    have a great need for this as this can reduce binary artifact sizes
    by ~200-300kB.
  - PR: [#1902]
- Added new `libm` crate feature to Wasmi. [#1860]
  - This allows to enforce `libm` usage.
- Added support to Wasmi CLI to print `funcref` and `externref` with `null` value. [#1839]
- Add support for hexdec encoded integer args to Wasmi CLI. [#1851]

### Changed

- Wasmi IR operators now store their results in accumulator registers. 🚀
  - With this, Wasmi uses the same interpreter architecture as the fastest Wasm interpreters, Wasm3 and Stitch.
  - Benchmarks concluded that Wasmi is on par and sometimes even exceeds performance of its competition now.
  - PRs:
    - [#1827]: Definitions for new Wasmi IR
    - [#1855]: Adjustments Wasmi Translator & Executor
  - Follow-up Optimizations:
    - [#1895]: Adds specialized `i{32,64}.add` operator variants.
    - [#1896]: Adds lowering from `isub` to `iadd` operators.
    - [#1905]: Make more SIMD operators return results in accumulator registers.
- New Wasmi execution optimizations: 🚀
  - Re-designed `CodeMap` to be lock-free & append-only. [#1898]
    - Wasmi makes full use of these `CodeMap` attributes which significantly
      improves Wasm to Wasm function call performance.
  - Only zero-initialize non-parameter function locals upon Wasm call. [#1893]
    - This significantly improves Wasm to Wasm function call performance.
  - CLI: disallow `v128` argument types. [#1848]
    - With this Wasmi CLI now mirrors Wasmtime CLI's behavior.
  - Improve `instance` preservation of same-instance calls. [#1878]
  - Translate `ref.is_null` via `i32.eqz` instead of `i64.eqz`. [#1861]

### Fixed

- Fix operand order in `v128_select_ssss` translation. [#1834]
  - Thanks to [@shumbo](https://github.com/shumbo) for the fix!
- Fix re-extraction of `mem0` after host function calls. [#1837]
  - Thanks to [@npiesco](https://github.com/npiesco) for the fix!
- Fixed incorrect NaN behavior for `f{32,64}.{ceil,floor,trunc}`. [#1860]

### Internal

- Automatically create release artifacts for Wasmi GitHub releases. [#1906]
- Added flag to steer LLVM away from bad codegen. [#1873]
- Added missing `std` crate feature forward from `wasmi` to `wasmi_ir`. [#1862]
- Update Wasmtime fuzzing oracle to v45. [#1867]
- Make benchmarks test properly under Windows. [#1885]
- Fixed a bug that `wat` based tests were not ignored on `!wat`. [#1883]
- Added a whole variety of new Rust based benchmarks:
  - PRs:
    - [#1870] : `sort`, `matrix_mul`, `prime_sieve`
    - [#1871] : `n-body`: physics simulation
    - [#1872] : `argon2`: password hashing
    - [#1877] :
      - `mandelbrot`
      - `spetralnorm`
      - `json_parsing`
      - `compression`
      - `word_count`

[#1827]: https://github.com/wasmi-labs/wasmi/pull/1827
[#1855]: https://github.com/wasmi-labs/wasmi/pull/1855
[#1895]: https://github.com/wasmi-labs/wasmi/pull/1895
[#1896]: https://github.com/wasmi-labs/wasmi/pull/1896
[#1905]: https://github.com/wasmi-labs/wasmi/pull/1905
[#1898]: https://github.com/wasmi-labs/wasmi/pull/1898
[#1893]: https://github.com/wasmi-labs/wasmi/pull/1893
[#1902]: https://github.com/wasmi-labs/wasmi/pull/1902
[#1839]: https://github.com/wasmi-labs/wasmi/pull/1839
[#1834]: https://github.com/wasmi-labs/wasmi/pull/1834
[#1837]: https://github.com/wasmi-labs/wasmi/pull/1837
[#1848]: https://github.com/wasmi-labs/wasmi/pull/1848
[#1851]: https://github.com/wasmi-labs/wasmi/pull/1851
[#1860]: https://github.com/wasmi-labs/wasmi/pull/1860
[#1861]: https://github.com/wasmi-labs/wasmi/pull/1861
[#1862]: https://github.com/wasmi-labs/wasmi/pull/1862
[#1878]: https://github.com/wasmi-labs/wasmi/pull/1878
[#1867]: https://github.com/wasmi-labs/wasmi/pull/1867
[#1870]: https://github.com/wasmi-labs/wasmi/pull/1870
[#1871]: https://github.com/wasmi-labs/wasmi/pull/1871
[#1872]: https://github.com/wasmi-labs/wasmi/pull/1872
[#1877]: https://github.com/wasmi-labs/wasmi/pull/1877
[#1883]: https://github.com/wasmi-labs/wasmi/pull/1883
[#1906]: https://github.com/wasmi-labs/wasmi/pull/1906
[#1873]: https://github.com/wasmi-labs/wasmi/pull/1873
[#1885]: https://github.com/wasmi-labs/wasmi/pull/1885

## `2.0.0-beta.2` - 2026-03-03

### Added

- Added `unstable` crate feature to `wasmi`, `wasmi_wast` and `wasmi_cli` crates. [#1825]
  - This enables unstable `rustc` features available in nightly Rust releases.
  - Concretely, this enables usage of Rust's unstable [`become` keyword] to enforce
    tail-calls in its instruction dispatch when `portable-dispatch` is disabled.
  - Enable `become` with `cargo build --no-default-features --features unstable`.
- Added proper `README.md` to Wasmi's CLI application. [#1824]

[`become` keyword]: https://doc.rust-lang.org/std/keyword.become.html

### Changed

- Clean-up `ResourceLimiter` API. [#1817]
  - `StoreLimits` now properly enforce panics if `trap_on_grow_failure` was enabled.
  - `memory_grow_failed` and `table_grow_failed` now take `MemoryError` and `TableError` respectively.
  - `LimiterError` is now a single variant `enum` making its use much simpler.

### Fixed

- CLI: fixed a panic when using the `run` command without arguments. [#1810]
  - Thanks to [polarathene](https://github.com/polarathene) for reporting the issue.
- Fixed an integer-overflow bug in the internal `Table::set_raw` API. [#1818]
  - Thanks to [sumleo](https://github.com/sumleo) for reporting the issue.
- Fixed a potential bug with `local.set` translation and SIMD. [#1821]

### Internal

- Redesigned Wasmi's internal `select` operators. [#1823]
  - The new design is simpler, performs similarly and requires fewer `select` operators.

[#1810]: https://github.com/wasmi-labs/wasmi/pull/1810
[#1817]: https://github.com/wasmi-labs/wasmi/pull/1817
[#1818]: https://github.com/wasmi-labs/wasmi/pull/1818
[#1821]: https://github.com/wasmi-labs/wasmi/pull/1821
[#1823]: https://github.com/wasmi-labs/wasmi/pull/1823
[#1824]: https://github.com/wasmi-labs/wasmi/pull/1824
[#1825]: https://github.com/wasmi-labs/wasmi/pull/1825

## `2.0.0-beta.1` - 2026-02-19

### Changed

- Wasmi's internal `Handle` trait no longer has a `From` super-trait. [#1804]
  - This fixes an issue from users with conflicting `From` impls for Wasmi handles
    such as `Func`, `Global`, etc..

[#1804]: https://github.com/wasmi-labs/wasmi/pull/1804

## `2.0.0-beta.0` - 2026-02-18

### Added

- Implemented some improvements for `wasmi::Table`.
  - Added `Ref` and `RefType` and make `wasmi::Table` operate on `Ref` instead of `Val`. [#1747]
    - This has be beneficial side-effect that `wasmi::Table` is now unaffected by
      the `simd` crate feature and no longer suffers from increased memory consumption.
    - Furthermore, this improves Wasmi's Wasmtime API mirror as Wasmtime also uses `Ref` and `RefType`.
  - Shrink `wasmi::Table` elements from 64-bit to 32-bit. [#1776]
    - This effectively halfs the memory consumption of `wasmi::Table` instances.
- Designed and integrated an entirely new internal IR for Wasmi. [#1655]
  - This affects both execution and translation performance.
  - New crate features have been added:
    - `portable-dispatch`:
        Enable to compile Wasmi on any platform supported by Rust
        However, this may significantly reduce execution performance.
    - `indirect-dispatch`:
        Enable to use less encoding space for Wasmi's internal IR.
        However, this may significantly reduce execution performance.
- Wasmi's executor now uses fixed 64-bits cells. [#1755]
  - This technically is an internal change but it yields observable improvements for users.
  - Enabling the `simd` crate feature no longer affects memory consumption or
    execution performance of non-`simd` Wasm code.
- Implement a variety of improvements for the Wasmi CLI application.
  - Added a bunch of new crate features to the `wasmi_cli` crate:
    - PRs: [#1784] [#1787] [#1788]
    - `wasi`: Enable WASI support. (default: ✅)
    - `wast`: Enable Wast support and `wast` command. (default: ✅)
    - `run`: Enable the `run` command (default: ✅)
    - `portable-dispatch`: Enable `wasmi`'s `portable-dispatch` crate feature. (default: ❌)
    - `indirect-dispatch`: Enable `wasmi`'s `indirect-dispatch` crate feature. (default: ❌)
  - Similar to Wasmtime's CLI, Wasmi now also features sub-commands: [#1799]
    - `run`: Executes a WebAssembly module.
    - `wast`: Executes a WebAssembly script.
  - The Wasmi CLI's command has been renamed from `wasmi_cli` to just `wasmi`. [#1798]
- Add `wasmi_wasi::add_to_externals` API. [#1785]
  - This is more efficient than the existing `add_to_linker` API and should
    be used instead if possible.
  - The Wasmi CLI application now makes use of this API in order to prepare
    its WASI environment.

### Changed

- Wasmi now uses Rust edition 2024 in the entire workspace. [#1759]
  - This does not affect users since Wasmi's MSRV did not change.

### Internal

- Use OIDC in Wasmi `coverage` CI job. [#1745]
- Wasmi differential fuzzing oracles are not optionally included. [#1758]
  - This allows to exclude fuzzing oracles to speed-up fuzzing and compile times.
- Add a new GitHub Actions CI job to check via `cargo-deny`. [#1761]
- Refactored `wasmi_collections` arena data structures. [#1771]
- Removed ancient Wasmi v0.31 as oracle for differential fuzzing. [#1777]
- Renamed internal `Untyped{Val,Ref}` types to `Raw{Val,Ref}`. [#1781]
- Refactor and unify Wasmi's internal handle types. [#1772]

[#1655]: https://github.com/wasmi-labs/wasmi/pull/1655
[#1745]: https://github.com/wasmi-labs/wasmi/pull/1745
[#1747]: https://github.com/wasmi-labs/wasmi/issues/1747
[#1758]: https://github.com/wasmi-labs/wasmi/pull/1758
[#1759]: https://github.com/wasmi-labs/wasmi/pull/1759
[#1761]: https://github.com/wasmi-labs/wasmi/pull/1761
[#1755]: https://github.com/wasmi-labs/wasmi/pull/1755
[#1771]: https://github.com/wasmi-labs/wasmi/pull/1771
[#1777]: https://github.com/wasmi-labs/wasmi/pull/1777
[#1781]: https://github.com/wasmi-labs/wasmi/pull/1781
[#1772]: https://github.com/wasmi-labs/wasmi/pull/1772
[#1776]: https://github.com/wasmi-labs/wasmi/pull/1776
[#1784]: https://github.com/wasmi-labs/wasmi/pull/1784
[#1787]: https://github.com/wasmi-labs/wasmi/pull/1787
[#1785]: https://github.com/wasmi-labs/wasmi/pull/1785
[#1788]: https://github.com/wasmi-labs/wasmi/pull/1788
[#1798]: https://github.com/wasmi-labs/wasmi/pull/1798
[#1799]: https://github.com/wasmi-labs/wasmi/pull/1799

## `1.0.9` - 2026-02-09

### Fixed

- Fixed a bug that Wasmi's translator would sometimes incorrectly merge `copy` instructions. [#1779]

[#1779]: https://github.com/wasmi-labs/wasmi/issues/1779

## `1.0.8` - 2026-01-29

### Fixed

- Fixed another bug with incorrect translation of `wide-arithmetic` ops followed by `local.set`. [#1762]

[#1762]: https://github.com/wasmi-labs/wasmi/issues/1762

## `1.0.7` - 2026-01-09

### Fixed

- Fixed a bug that `local.set` fusion with some `wide-arithmetic` ops was working incorrectly. [#1756]
  - Thanks to [louismerlin](https://github.com/louismerlin) for the detailed bug report.

[#1756]: https://github.com/wasmi-labs/wasmi/issues/1756

## `1.0.6` - 2025-12-25

### Fixed

- Fixed a bug that local preservation of Wasm `loop`s was missing. [#1748]
  - Thanks to [davnavr](https://github.com/davnavr) for reporting the bug.

[#1748]: https://github.com/wasmi-labs/wasmi/issues/1748

## `1.0.5` - 2025-12-19

### Fixed

- Fix a bug in the execution of `i{32,64}.rem_s(MAX, -1)`. [rev-1c3682f]
  - The Wasm spec demanded to return `0` while Wasmi trapped with `integer-overflow`.
  - Thanks to [davnavr](https://github.com/davnavr) for the detailed bug report.

[rev-1c3682f]: https://github.com/wasmi-labs/wasmi/commit/1c3682fb8e6bc5ceb4a272199782de7400fe7e88

## `1.0.4` - 2025-12-10

### Fixed

- Fix `Config::set_max_stack_height` check. [#1727]
  - Thanks to [gramseyer](https://github.com/gramseyer) for the fix!

[#1727]: https://github.com/wasmi-labs/wasmi/pull/1727

## `1.0.3` - 2025-12-06

### Fixed

- Fixed a bug that `Config::set_max_cached_stacks` set the recursion limit instead. [#1721]
  - Thanks to [Robert MacWha](https://github.com/Robert-MacWha) for reporting the issue.

[#1721]: https://github.com/wasmi-labs/wasmi/pull/1721

## `1.0.2` - 2025-12-06

### Fixed

- Fixed a memory leak in `ByteBuffer` introduced in the last patch. [#1722]
  - Thanks to [Robert MacWha](https://github.com/Robert-MacWha) for reporting the issue.

## `1.0.1` - 2025-12-05

### Fixed

- Fixed a bug when trying to grow `Memory` beyond the system's memory limits. [#1722]
  - Thanks to Robert T. Morris (RTM) for reporting this bug!

[#1722]: https://github.com/wasmi-labs/wasmi/pull/1722

## `1.0.0` - 2025-12-03

This release comes with a blog post: [Wasmi 1.0](https://wasmi-labs.github.io/blog/posts/wasmi-1.0/)

### Added

- Added conversions between `TrapCode` and `u8`. [#1651]

### Fixed

- Fix SIMD usage in Wasmi's C-API. [#1676]

### Changed

- Adjust `table.grow` behavior to match Wasmtime's limits. [#1710]

### Removed

- Remove all deprecated items from Wasmi's API: [#1634]
  - Removed deprecated types:
    - [`StackLimits`](https://docs.rs/wasmi/0.51.2/wasmi/struct.StackLimits.html)
    - [`InstancePre`](https://docs.rs/wasmi/0.51.2/wasmi/struct.InstancePre.html)
    - [`LinkerBuilder`](https://docs.rs/wasmi/0.51.2/wasmi/struct.LinkerBuilder.html)
  - Removed deprecated methods and modules:
    - [`Module::new_streaming`](https://docs.rs/wasmi/0.51.2/wasmi/struct.Module.html#method.new_streaming)
    - [`Module::new_streaming_unchecked`](https://docs.rs/wasmi/0.51.2/wasmi/struct.Module.html#method.new_streaming_unchecked)
    - [`Config::set_stack_limits`](https://docs.rs/wasmi/0.51.2/wasmi/struct.Config.html#method.set_stack_limits)
    - [`Config::set_cached_stack`](https://docs.rs/wasmi/0.51.2/wasmi/struct.Config.html#method.set_cached_stacks)
    - [`Linker::instantiate`](https://docs.rs/wasmi/0.51.2/wasmi/struct.Linker.html#method.instantiate)
    - [`wasmi_wasi::add_to_linker_builder`](https://docs.rs/wasmi_wasi/0.51.2/wasmi_wasi/sync/fn.add_to_linker_builder.html)
    - [`wasmi::state`](https://docs.rs/wasmi/0.51.2/wasmi/state/index.html)
    - [`wasmi::core`](https://docs.rs/wasmi/0.51.2/wasmi/core/index.html)

### Internal

- Enable `reference-types` in Wasmi's fuzzing infrastructure. [#1708]
- Improve Wasmi's Wast runner:
  - Improve NaN checks of Wasmi's Wast runner. [#1683]
  - Improve error messages for value mismatches. [#1682]
- Minor renamings to simplify integration of [Wasmi's new IR](https://github.com/wasmi-labs/wasmi/pull/1650).
  - `Reg` -> `Slot` [#1653]
  - `Instruction` -> `Op` [#1652]
- Refactor `wasmi_ir` to reduce compile times. [#1640]
- Allocate fewer function local constants during Wasm -> Wasmi translation. [#1638]

[#1634]: https://github.com/wasmi-labs/wasmi/pull/1634
[#1638]: https://github.com/wasmi-labs/wasmi/pull/1638
[#1640]: https://github.com/wasmi-labs/wasmi/pull/1640
[#1651]: https://github.com/wasmi-labs/wasmi/pull/1651
[#1652]: https://github.com/wasmi-labs/wasmi/pull/1652
[#1653]: https://github.com/wasmi-labs/wasmi/pull/1653
[#1676]: https://github.com/wasmi-labs/wasmi/pull/1676
[#1682]: https://github.com/wasmi-labs/wasmi/pull/1682
[#1683]: https://github.com/wasmi-labs/wasmi/pull/1683
[#1708]: https://github.com/wasmi-labs/wasmi/pull/1708
[#1710]: https://github.com/wasmi-labs/wasmi/pull/1710

## `0.51.5` - 2025-12-06

### Fixed

- Fixed a bug that `Config::set_max_cached_stacks` set the recursion limit instead. [#1721]
  - Thanks to [Robert MacWha](https://github.com/Robert-MacWha) for reporting the issue.


## `0.51.4` - 2025-12-06

### Fixed

- Fixed a memory leak in `ByteBuffer` introduced in the last patch. [#1722]
  - Thanks to [Robert MacWha](https://github.com/Robert-MacWha) for reporting the issue.

## `0.51.3` - 2025-12-05

### Fixed

- Fixed a bug when trying to grow `Memory` beyond the system's memory limits. [#1722]
  - Thanks to Robert T. Morris (RTM) for reporting this bug!

## `0.51.2` - 2025-11-18

### Fixed

- Fixed a bug that caused miscalculation of function frame sizes. [#1699]
  - This only affected Wasm modules with very large functions with well over 30k instructions.
  - This bug was introduced in Wasmi v0.49.0.
- Fixed a bug that may cause incorrect fuel consumption for some `bulk-memory` table instructions. [#1690]

[#1699]: https://github.com/wasmi-labs/wasmi/pull/1699
[#1690]: https://github.com/wasmi-labs/wasmi/pull/1690

## `0.51.1` - 2025-08-25

### Fixed

- Fixed a bug that caused lazily compiled functions to be stuck
  at compiling when running out of fuel during translation. [#1648]

[#1648]: https://github.com/wasmi-labs/wasmi/pull/1648

## `0.51.0` - 2025-08-13

### Changed

- Redesign the stack limits `Config` API. [#1631]
  - Deprecated the `StackLimits` type and `Config::set_stack_limits` method.
  - Deprecated the `Config::cached_stacks` method.
  - Added `Config::set_{max_recursion_depth,min_stack_height,max_stack_height}` methods.

[#1631]: https://github.com/wasmi-labs/wasmi/pull/1631

## `0.50.0` - 2025-08-11

This is supposedly the final release before Wasmi 1.0.0.

### Added

- This version ships with an entirely new Wasm bytecode to Wasmi bytecode translator.
  - The new translator is ~5-10% faster than the old one.
  - Fuel-metering is no longer an afterthought and thus comes nearly for free.
  - The new codebase is much simpler to maintain and reason about.
  - Wasmi bytecode generated by the new translator shows similar performance as the old one.
  - The new translator provides a lot more information to Wasmi's optimizer
    which allows for new optimizations in upcoming Wasmi releases.
  - PRs: [#1512] [#1618]
- Add lowerings for xor instructions when used in comparisons.
  - This reduced the number of Wasmi bytecode instructions by a whopping 20
    which might have positive effects on execution performance due to decreased cache
    pressure.
  - PRs: [#1625]

### Changed

- Removed Wasmi bytecode instructions that are no longer generated by the new translator.
  - This also reduces the number of Wasmi bytecode instructions by 8 which
    might have positive effects on execution performance due to decreased cache
    pressure.
  - PRs: [#1623] [#1624]

### Internal

- Remove some Wasmi dependencies.
  - Namely, `smallvec`, `multi-stash` and `arrayvec`.
  - PRs: [#1620] [#1626]

[#1512]: https://github.com/wasmi-labs/wasmi/pull/1512
[#1618]: https://github.com/wasmi-labs/wasmi/pull/1618
[#1620]: https://github.com/wasmi-labs/wasmi/pull/1620
[#1626]: https://github.com/wasmi-labs/wasmi/pull/1626
[#1625]: https://github.com/wasmi-labs/wasmi/pull/1625
[#1623]: https://github.com/wasmi-labs/wasmi/pull/1623
[#1624]: https://github.com/wasmi-labs/wasmi/pull/1624

## `0.49.1` - 2025-08-10

### Fixes

- Fix negated `f{32,64}.cmp+select` op-code fusion. [#1612]

[#1612]: https://github.com/wasmi-labs/wasmi/pull/1612

## `0.49.0` - 2025-08-07

The deprecations introduced in this version prepares Wasmi for its 1.0 release.

### Changed

- Deprecate `wasmi::core` module re-export. [#1605]
  - Public facing definitions are now re-exported from `wasmi`'s
    crate root which users should use instead.
- Improve Wasmi's Wasmtime API mirror:
  - Make `ExternRef` non-nullable and introduce new nullable `Ref` type. [#1603]
    - Wasmtime uses `Option<ExternRef>` instead which is very similar.
    - `Ref<ExternRef>` can be converted to `Option<ExternRef>` using the `val` method.
  - Remove `FuncRef` type in favor of `Ref<Func>` [#1604]
    - Wasmtime uses `Option<Func>` instead which is very similar.
    - `Ref<Func>` can be converted to `Option<Func>` using the `val` method.
  - Deprecate `InstancePre` and `Linker::instantiate` [#1602]
    - Enable fuel metering and set fuel to zero before instantiation
      in order to prevent running a Wasm module's `start` function upon
      instantiation.
  - Deprecate `LinkerBuilder` type. [#1601]
    - Use `Linker` or `Instance::new` instead.

## Internal

- Refactor and clean-up Wasmi's `.wast` test facilities.
  - [#1591] [#1586] [#1585] [#1581] [#1579] [#1592]
- Add `.wast` tests or convert unit translation tests to `.wast`.
  - [#1569] [#1575] [#1580]

[#1605]: https://github.com/wasmi-labs/wasmi/pull/1605
[#1604]: https://github.com/wasmi-labs/wasmi/pull/1604
[#1603]: https://github.com/wasmi-labs/wasmi/pull/1603
[#1602]: https://github.com/wasmi-labs/wasmi/pull/1602
[#1601]: https://github.com/wasmi-labs/wasmi/pull/1601
[#1591]: https://github.com/wasmi-labs/wasmi/pull/1591
[#1586]: https://github.com/wasmi-labs/wasmi/pull/1586
[#1585]: https://github.com/wasmi-labs/wasmi/pull/1585
[#1581]: https://github.com/wasmi-labs/wasmi/pull/1581
[#1580]: https://github.com/wasmi-labs/wasmi/pull/1580
[#1579]: https://github.com/wasmi-labs/wasmi/pull/1579
[#1592]: https://github.com/wasmi-labs/wasmi/pull/1592
[#1575]: https://github.com/wasmi-labs/wasmi/pull/1575
[#1569]: https://github.com/wasmi-labs/wasmi/pull/1569

## `0.48.0` - 2025-07-21

### Added

- Added Wasm `reinterpret` operators to `wasmi_core::wasm` API. 

### Changed

- Marked `Module::new_streaming[_unchecked]` API deprecated. [#1540]
  - Reason for the deprecation:
    - The streaming Wasm module creation is not a great fit for Wasmi's target usage.
    - No users are known that depend on this functionality - please inform us if you do!
    - Streaming Wasm module creating has a performance overhead when not needed.
- Changed `CompilationMode` default to `CompilationMode::LazyTranslation`. [#1530]
  - With this default Wasm is still validated eagerly but tranlated to Wasmi IR lazily.
    This gives the best of both worlds: fast startup times while avoiding partial validation.
- Update Wasmtime dependencies to v34. [#1563]

### Fixed

- Fixed a bug that `f{32,64}.copysign` with immediate `rhs` operands won't bump fuel. [#1539]
- Fixed incorrect optimization application for `i64.mul_wide_s`. [#1545] [#1546]
- Fixed an `integer-overflow` that could happen when reading or writing memory. [#1554]

### Internal

- Optimize `ControlFrame` memory footprint slightly. [#1534]
- Slightly optimize `fuse_nez` and `fuse_eqz` routines. [#1559]
- Simplified lots of `FuncTranslator` logic. E.g. [#1542] [#1550] [#1552]
- Add some new Wasmi specific `.wast` test cases. [#1561] [#1562]
- Prepare for new Wasmi translator implementation.
  - [#1532] [#1537] [#1541] [#1553] [#1558] [#1560]

[#1530]: https://github.com/wasmi-labs/wasmi/pull/1530
[#1534]: https://github.com/wasmi-labs/wasmi/pull/1534
[#1539]: https://github.com/wasmi-labs/wasmi/pull/1539
[#1540]: https://github.com/wasmi-labs/wasmi/pull/1540
[#1542]: https://github.com/wasmi-labs/wasmi/pull/1542
[#1545]: https://github.com/wasmi-labs/wasmi/pull/1545
[#1546]: https://github.com/wasmi-labs/wasmi/pull/1546
[#1550]: https://github.com/wasmi-labs/wasmi/pull/1550
[#1552]: https://github.com/wasmi-labs/wasmi/pull/1552
[#1554]: https://github.com/wasmi-labs/wasmi/pull/1554
[#1555]: https://github.com/wasmi-labs/wasmi/pull/1555
[#1559]: https://github.com/wasmi-labs/wasmi/pull/1559
[#1561]: https://github.com/wasmi-labs/wasmi/pull/1561
[#1562]: https://github.com/wasmi-labs/wasmi/pull/1562
[#1563]: https://github.com/wasmi-labs/wasmi/pull/1563
[#1532]: https://github.com/wasmi-labs/wasmi/pull/1532
[#1537]: https://github.com/wasmi-labs/wasmi/pull/1537
[#1541]: https://github.com/wasmi-labs/wasmi/pull/1541
[#1553]: https://github.com/wasmi-labs/wasmi/pull/1553
[#1558]: https://github.com/wasmi-labs/wasmi/pull/1558
[#1560]: https://github.com/wasmi-labs/wasmi/pull/1560

## `0.47.2` - 2025-12-06

### Fixed

- Fixed a memory leak in `ByteBuffer` introduced in the last patch. [#1722]
  - Thanks to [Robert MacWha](https://github.com/Robert-MacWha) for reporting the issue.

## `0.47.1` - 2025-12-05

### Fixed

- Fixed a bug when trying to grow `Memory` beyond the system's memory limits. [#1722]
  - Thanks to Robert T. Morris (RTM) for reporting this bug!

## `0.47.0` - 2025-05-30

### Changed

- Remove the `downcast-rs` dependency from Wasmi crates. [#1517]
- Bump the minimum supported Rust version (MSRV) to Rust 1.86. [#1518]
  - This change was necessitated by the removal of `downcast-rs`.

### Internal

- Lower `select` instructions more aggressively. [#1526]
  - This significantly reduced the number of different `select` instruction
    variants and thus might have positive affects on Wasmi's execution performance.

[#1517]: https://github.com/wasmi-labs/wasmi/pull/1517
[#1518]: https://github.com/wasmi-labs/wasmi/pull/1518
[#1526]: https://github.com/wasmi-labs/wasmi/pull/1526

## `0.46.0` - 2025-05-08

### Changed

- `Store<T>::new` no longer requires `T: 'static`. [#1507]
    - The `T: 'static` requirement was introduced in `v0.45.0` in [#1449].
- Improve host function call performance. [#1506]

### Internal

- Updated dependencies. [#1509]

[#1506]: https://github.com/wasmi-labs/wasmi/pull/1506
[#1507]: https://github.com/wasmi-labs/wasmi/pull/1507
[#1509]: https://github.com/wasmi-labs/wasmi/pull/1509

## `0.45.0` - 2025-05-06

### Added

- Added support for Wasm function call resumption after running out of fuel. [#1498]
  - This feature is very useful when using Wasmi inside a scheduler that works with
    Wasmi's fuel metering to provide amount of compute units to different Wasm execution
    threads for example.
- Added missing `wasmi_core::simd` API functions for `relaxed-simd`. [#1447]
- Added implementations for Rust's `Error` trait for all  `wasmi` error types on `no_std`. [#1462]

### Changed

- Avoid performing duplicate type and validation checks in `Linker::instantiate`. [#1476]
- Updated `wasm-tools` dependencies to v228. [#1463]
- Removed most of `wasmi_core::TypedVal`'s API. [#1457]
  - The newer `wasmi_core::wasm` API is to be preferred and provides the same functionality.

### Fixed

- Fixed a bug that Wasmi did not make `wasmparser`'s parser aware of enabled Wasm features. [#1502]
  - Making `wasmparser` aware of the enabled Wasm features allows it to detect malformed Wasm
    binaries during parsing.

### Internal

- Make Wasmi's executor non-generic over the `Store`'s `T`. [#1449]
- Changes to Wasmi's IR:
  - Removed all conditional return instructions. [#1486]
    - This allows Wasmi to apply its powerful cmp+branch fusion in more places.
  - Remove most of the `bulk-memory` (and `bulk-table`) instruction variants. [#1489]
    - Wasmi still has optimized variants for the most common cases.
  - Add new logical-comparator instructions. [#1494]
    - This further enhances Wasmi's powerful cmp+branch instruction fusion.
  - Add negated `f{32,64}.{lt,le}` instructions. [#1496]
    - This allows Wasmi to apply its cmp+nez fusion for `f{32,64}.{le,lt}` instructions as well.
  - Re-design Wasmi's `select` instructions. [#1497]
    - This allows to use Wasmi's powerful cmp op-code fusion for `select` instructions.
- Moved many `wasmi` internals into `wasmi_core`:
  - Add `FuncType` [#1458]
  - Add `Fuel`, `Memory`, `Table`, `Global`, `ResourceLimiter` [#1464]
  - Replace uses in `wasmi` with `wasmi_core` definitions. [#1460]

[#1447]: https://github.com/wasmi-labs/wasmi/pull/1447
[#1449]: https://github.com/wasmi-labs/wasmi/pull/1449
[#1457]: https://github.com/wasmi-labs/wasmi/pull/1457
[#1458]: https://github.com/wasmi-labs/wasmi/pull/1458
[#1460]: https://github.com/wasmi-labs/wasmi/pull/1460
[#1462]: https://github.com/wasmi-labs/wasmi/pull/1462
[#1463]: https://github.com/wasmi-labs/wasmi/pull/1463
[#1464]: https://github.com/wasmi-labs/wasmi/pull/1464
[#1476]: https://github.com/wasmi-labs/wasmi/pull/1476
[#1486]: https://github.com/wasmi-labs/wasmi/pull/1486
[#1489]: https://github.com/wasmi-labs/wasmi/pull/1489
[#1494]: https://github.com/wasmi-labs/wasmi/pull/1494
[#1496]: https://github.com/wasmi-labs/wasmi/pull/1496
[#1497]: https://github.com/wasmi-labs/wasmi/pull/1497
[#1498]: https://github.com/wasmi-labs/wasmi/pull/1498
[#1502]: https://github.com/wasmi-labs/wasmi/pull/1502

## `0.44.1` - 2025-05-04

### Fixed

- Fixed a bug with executing SIMD `store_lane` instructions. [#1450]

[#1450]: https://github.com/wasmi-labs/wasmi/pull/1450

## `0.44.0` - 2025-03-29

### Added

- Add support for the Wasm `relaxed-simd` proposal. [#1443]
  - All `relaxed-simd` operators behave deterministically on all platforms supported by Wasmi.
  - Users have to enable the `simd` crate feature in order to use `relaxed-simd` capabilities.
  - Note that enabling the `simd` crate feature may regress Wasm execution and memory consumption
    performance.

### Changed

- Wasmi's CLI now prints multiple results on a new line each. [#1438]
  - With this change Wasmi's CLI and Wasmtime's CLI have the same behavior.

[#1438]: https://github.com/wasmi-labs/wasmi/pull/1438
[#1443]: https://github.com/wasmi-labs/wasmi/pull/1443

## `0.43.1` - 2025-03-29

### Fixed

- Add missing `WasmTy` implementation for `V128` [#1437]
  - This prevented using `V128` parameters and results in the `TypedFunc` API.
  - Note that it was still possible to use `V128` with the `Func::call` API.
- Fixed a bug executing `i8x16.replace_lane` with immediate parameter. [#1444]

[#1437]: https://github.com/wasmi-labs/wasmi/pull/1437
[#1444]: https://github.com/wasmi-labs/wasmi/pull/1444

## `0.43.0` - 2025-03-27

### Added

- Added support for the Wasm `simd` proposal. [#1364]
  - Users have to opt-in to use this feature by enabling Wasmi's `simd` crate feature.
  - Note: enabling `simd` may introduce Wasm execution overhead, increase memory consumption
          increase compiled artifact size and compile times for Wasmi crates. So use `simd`
          only if your use case needs it.

### Changed

- Wasmi's minimum supported Rust version is now Rust 1.83. [#1405]

### Internal

- Move all Wasm spec tests over to the `wasmi_wast` crate. [#1403]
  - This solves a cyclic dev-dependency issue between `wasmi` and `wasmi_wast` crates.
- Updated `wasm-tools` and Wasmtime dependencies. [#1404]

[#1364]: https://github.com/wasmi-labs/wasmi/issues/1364
[#1403]: https://github.com/wasmi-labs/wasmi/pull/1403
[#1404]: https://github.com/wasmi-labs/wasmi/pull/1404
[#1405]: https://github.com/wasmi-labs/wasmi/pull/1405

## `0.42.1` - 2025-03-20

### Fixed

- Fixed a bug in `i64.mul_wide_{s,u}` instruction constant evaluation. [#1397]

[#1397]: https://github.com/wasmi-labs/wasmi/pull/1397

## `0.42.0` - 2025-03-11

### Added

- Added support for the Wasm `wide-arithmetic` proposal. [#1369]
    - The `wide-arithmetic` proposal is disabled by default in `wasmi`
      library and enabled by default in the Wasmi CLI.

### Changed

- Optimized memory accesses with a constant `ptr` value. [#1381]

### Internal

- Update `wasm-tools` dependencies from v226 to v227. [#1380]

[#1369]: https://github.com/wasmi-labs/wasmi/pull/1369
[#1380]: https://github.com/wasmi-labs/wasmi/pull/1380
[#1381]: https://github.com/wasmi-labs/wasmi/pull/1381

## `0.41.3` - 2025-12-06

### Fixed

- Fixed a memory leak in `ByteBuffer` introduced in the last patch. [#1722]
  - Thanks to [Robert MacWha](https://github.com/Robert-MacWha) for reporting the issue.

## `0.41.2` - 2025-12-05

### Fixed

- Fixed a bug when trying to grow `Memory` beyond the system's memory limits. [#1722]
  - Thanks to Robert T. Morris (RTM) for reporting this bug!

## `0.41.1` - 2025-03-11

### Fixed

- Fixed a Wasmi CLI crash when using `.wat` formatted Wasm files. [#1385]
- Fixed a crash when translating `memory.grow` with an `i64.const` delta parameter. [#1384]
  - Note: this can only occur when using the Wasm `memory64` proposal.

[#1384]: https://github.com/wasmi-labs/wasmi/pull/1384
[#1385]: https://github.com/wasmi-labs/wasmi/pull/1385

## `0.41.0` - 2025-03-10

### Added

- Added support for the Wasm `memory64` proposal. [#1371]
    - The `memory64` proposal is enabled by default in `wasmi` and the Wasmi CLI.
- Added support for the Wasm `custom-page-sizes` proposal. [#1349]
    - The `custom-page-sizes` proposal is enabled by default in `wasmi` and the Wasmi CLI.
- Added support to for Wat inputs in `Module::new` and `Module::new_unchecked`. [#1328]
    - There deliberately is no Wat support in `Module::new_streaming` since Wat cannot be stream compiled.

### Fixed

- Fixed a bug that could lead to crashes when tail calling host functions. [#1329]
- Fixed a bug that `no_mange` and `export_name` where used at the same time. [#1337]

### Changed

- Bumped Minimum Support Rust Version to v1.82. [#1375]
- The `memory.grow` and `table.grow` instructions now trap instead of panic when out of system memory.
  - This change was part of the changes introduced by the support
    for the Wasm `memory64` and `custom-page-sizes` proposals.

### Internal

- No longer use `libm` default features. [#1322]
- Implemented several improvements to our fuzzing infrastructure:
    - Significantly improved Wasmtime translation (JIT) times. [#1339]
    - Improve debug output of fuzzers. [#1344]
    - Differential fuzzer now uses fuzz input to randomize function parameters. [#1348]
    - Allow fuzzing the Wasm `custom-page-sizes` proposal implementation. [#1354]
    - Allow fuzzing the Wasm `memory64` proposal implementation. [#1379]
- Update the Wasm spec testsuite. [#1361]
- Update `wasm-tools` dependencies to v226. [#1374]
- Update to `string-interner` v0.19. [#1367]

[#1322]: https://github.com/wasmi-labs/wasmi/pull/1322
[#1328]: https://github.com/wasmi-labs/wasmi/pull/1328
[#1329]: https://github.com/wasmi-labs/wasmi/pull/1329
[#1337]: https://github.com/wasmi-labs/wasmi/pull/1337
[#1339]: https://github.com/wasmi-labs/wasmi/pull/1339
[#1344]: https://github.com/wasmi-labs/wasmi/pull/1344
[#1348]: https://github.com/wasmi-labs/wasmi/pull/1348
[#1349]: https://github.com/wasmi-labs/wasmi/pull/1349
[#1354]: https://github.com/wasmi-labs/wasmi/pull/1354
[#1361]: https://github.com/wasmi-labs/wasmi/pull/1361
[#1367]: https://github.com/wasmi-labs/wasmi/pull/1367
[#1375]: https://github.com/wasmi-labs/wasmi/pull/1375
[#1374]: https://github.com/wasmi-labs/wasmi/pull/1374
[#1371]: https://github.com/wasmi-labs/wasmi/pull/1371
[#1379]: https://github.com/wasmi-labs/wasmi/pull/1379

## `0.40.0` - 2024-11-27

This release focuses on compile time improvements for Wasmi,
significantly reducing the time it takes to compile Wasmi and
decrease its compiled artifact size.

### Added

- Added optimization for `load` and `store` lowering. [#1303]
    - This reduces the total number of Wasmi instructions.
- Added `prefix-symbols` crate feature to `wasmi_c_api_impl` crate. [#1315]
    - This allows to prefix all exported symbols with `wasmi_` in order to
      avoid duplicate symbols when linking multiple Wasm runtimes implementing
      the Wasm C-API.

### Fixed

- C-API
    - Fix a minor compilation issue. [#1296]
    - Fix the name of `wasmi_config_compilation_mode_set` [#1298]
- Conditionally forward the `string-interner/std` crate feature. [#1304]
- Fix Wasmtime fuzzer oracle config usage. [#1314]

### Changed

- Bumped minimum supported Rust version from v1.79 -> v1.80. [#1318]
- Replace the `wasmparser-nostd` fork with upstream `wasmparser`. [#1141]
    - This allows Wasmi to implement new Wasm proposals.
    - Unfortunately this update also regresses Wasmi translation performance
      by roughly 5-15% depending on the exact Wasm blob and translation mode.
- Update the `string-interner` and `hashbrown` dependencies. [#1305]

### Internal

- Update the `wast` dependency for Wasmi's Wast runner. [#1306]
- Update `wasm-tools` dependencies to `v0.221`. [#1318]

[#1141]: https://github.com/wasmi-labs/wasmi/pull/1141
[#1296]: https://github.com/wasmi-labs/wasmi/pull/1296
[#1298]: https://github.com/wasmi-labs/wasmi/pull/1298
[#1303]: https://github.com/wasmi-labs/wasmi/pull/1303
[#1304]: https://github.com/wasmi-labs/wasmi/pull/1304
[#1305]: https://github.com/wasmi-labs/wasmi/pull/1305
[#1306]: https://github.com/wasmi-labs/wasmi/pull/1306
[#1314]: https://github.com/wasmi-labs/wasmi/pull/1314
[#1315]: https://github.com/wasmi-labs/wasmi/pull/1315
[#1318]: https://github.com/wasmi-labs/wasmi/pull/1318

## `0.39.1` - 2024-11-06

### Fixed

- Fixed a bug when translating double negations in expression contexts. [#1293]

[#1293]: https://github.com/wasmi-labs/wasmi/pull/1293

## `0.39.0` - 2024-11-04

### Added

- Add new `Linker` APIs. [#1281]
  - `Linker::instance`: conveniently add exports from an instance to a linker.
  - `Linker::alias_module`: alias module definitions via another name.
  - `Linker::allow_shadowing`: enable to shadow previous definitions without errors.
- Add `hash-collections` and `prefer-btree-collections` crate features to the `wasmi` crate. [#1265]
    - This allows for more fine grained control over Wasmi
      dependencies to further decrease compile times.
- Add lowering of compare instructions and fused branch+compare instructions. [#1243]
    - This improved performance for certain workloads and
      reduced the total Wasmi instruction count significantly.

### Fixed

- Fixed a bug in translation of fused `cmp+branch` instructions with huge offsets.
  - This was fixed as a side product in [#1243].

### Removed

- Removed the `no-hash-maps` crate feature. [#1265]
- Removed some minor `wasmi` crate dependencies. [#1266] [#1267]
  - This should improve compile times of the `wasmi` crate slightly.

### Internal

- Modernize fuzzer and significantly improve fuzzing test coverage.
  - Reworked `differential` fuzzing entirely. [#1257]
    - This also improves handling of non-deterministic behavior
      between Wasm runtimes in `differential` fuzzing.
  - Add `wasmi_fuzz` crate for better code organization. [#1252]
  - Merged `translate` and `translate_metered` fuzzers. [#1249]
- Modernize Wasmi `.wast` directives runner. [#1279]
  - Overall this significantly improved readability and maintainability
    of the Wasmi `.wast` directives runner.

[#1243]: https://github.com/wasmi-labs/wasmi/pull/1243
[#1249]: https://github.com/wasmi-labs/wasmi/pull/1249
[#1252]: https://github.com/wasmi-labs/wasmi/pull/1252
[#1257]: https://github.com/wasmi-labs/wasmi/pull/1257
[#1265]: https://github.com/wasmi-labs/wasmi/pull/1265
[#1266]: https://github.com/wasmi-labs/wasmi/pull/1266
[#1267]: https://github.com/wasmi-labs/wasmi/pull/1267
[#1279]: https://github.com/wasmi-labs/wasmi/pull/1279
[#1281]: https://github.com/wasmi-labs/wasmi/pull/1281

## `0.38.0` - 2024-10-06

### Added

- Add `no-hash-maps` crate feature to Wasmi CLI and enable it by default. [#1225]

### Internal

- Rename various instructions and add `ShiftAmount` abstraction. [#1221]
- Use Rust's `ControlFlow` utility. [#1223]
- Use `get_memory` in `load` and `store` execution handlers. [#1224]

[#1221]: https://github.com/wasmi-labs/wasmi/pull/1221
[#1223]: https://github.com/wasmi-labs/wasmi/pull/1223
[#1224]: https://github.com/wasmi-labs/wasmi/pull/1224
[#1225]: https://github.com/wasmi-labs/wasmi/pull/1225

## `0.37.2` - 2024-10-04

### Added

- Added a new `extra-checks` crate feature to the `wasmi` crate. [#1217]

    - This improves unreachability checks in when `debug-assertions` or `extra-checks` are enabled.
    - If `extra-checks` are disabled, some technically unnecessary runtime checks are no longer performed.
    - Use `extra-checks` if your focus is on safety, disable if your focus is on performance.

### Fixed

- Fixed a bug in local preservation when translating Wasm `loop` control flow. [#1218]

[#1217]: https://github.com/wasmi-labs/wasmi/pull/1217
[#1218]: https://github.com/wasmi-labs/wasmi/pull/1218

## `0.37.1` - 2024-10-01

### Fixed

- Fixed a bug in `select` translation constant propagation. [#1213]

[#1213]: https://github.com/wasmi-labs/wasmi/pull/1213

## `0.37.0` - 2024-09-30

### Added

- Added support for Wasm `multi-memory` proposal. [#1191]
- Added `Store::call_hook` API. [#1144]
  - Contributed by [emiltayl](https://github.com/emiltayl).

### Changed

- Updated WASI dependencies. [#1140]
  - This fixes some long-standing bugs in the `wasmi_wasi` crate.

### Fixed

- This release includes all fixes that have been backported to `v0.36.1`, `v0.36.2` and `v0.36.5`.

### Internal

- Add new Wasmi bytecode. [#1152]
  - This was a major undertaking with lots of sub-issues and PRs.
  - The Wasmi bytecode definitions now reside in their own [`wasmi_ir` crate].
  - Most of the definitions are sourced from a single Rust macro to reduce maintenance friction.
- Remove unnecessary `iextend` instructions. [#1147]
- Changed encoding for Wasmi `call_indirect` instructions. [#1156]
  - The new encoding improves performance and reduces the number of function local constants.
- Changed encoding for Wasmi `select` instructions. [#1157]
  - The new encoding is more straight-forward and aims to simplify the Wasmi executor and translator.
- Changed encoding for Wasmi `br_table` instruction. [#1158]
  - The new encoding improves performance and memory consumption for certain use cases.
- Minor improvements to Wasmi bytecode.
  - `MemoryGrowBy` now takes `u32` delta. [#1193]
  - Improved `storeN` encoding with immediates. [#1194]

[#1144]: https://github.com/wasmi-labs/wasmi/pull/1144
[#1147]: https://github.com/wasmi-labs/wasmi/pull/1147
[#1140]: https://github.com/wasmi-labs/wasmi/pull/1140
[#1152]: https://github.com/wasmi-labs/wasmi/pull/1152
[#1156]: https://github.com/wasmi-labs/wasmi/pull/1156
[#1157]: https://github.com/wasmi-labs/wasmi/pull/1157
[#1158]: https://github.com/wasmi-labs/wasmi/pull/1158
[#1191]: https://github.com/wasmi-labs/wasmi/pull/1191
[#1193]: https://github.com/wasmi-labs/wasmi/pull/1193
[#1194]: https://github.com/wasmi-labs/wasmi/pull/1194

[`wasmi_ir` crate]: https://crates.io/crates/wasmi_ir

## `0.36.5` - 2024-10-11

### Fixed

- Fixed a bug with `table.get` translation when `index` is a preserved register. [#commit-b4e78d]

[#commit-82c938]: https://github.com/wasmi-labs/wasmi/commit/82c9388f1d54e4e74e1b581f11978b4028eeaba2

## `0.36.4` - 2024-10-03

### Fixed

- Fixed a bug in local preservation when translating Wasm `loop` control flow. [#1218]

[#1218]: https://github.com/wasmi-labs/wasmi/pull/1218

## `0.36.3` - 2024-10-01

### Fixed

- Fixed a bug in `select` translation constant propagation. [#1213]

[#1213]: https://github.com/wasmi-labs/wasmi/pull/1213

## `0.36.2` - 2024-09-28

### Fixed

- Fix miri reported UB in `FuncRef` and `ExternRef` conversions. [#1201]
- Fix bug in `table.init` from imported `global.get` values. [#1192]

### Changed

- Changed some `inline` annotations in the Wasmi executor. [#commit-b4e78d]
    - This change had minor positive effects on the performance of commonly executed Wasmi instructions.

[#1192]: https://github.com/wasmi-labs/wasmi/pull/1192
[#1201]: https://github.com/wasmi-labs/wasmi/pull/1201
[#commit-b4e78d]: https://github.com/wasmi-labs/wasmi/commit/b4e78d23451cb40a7b43404f8e6e868a362b7985

## `0.36.1` - 2024-09-20

### Fixed

- Fixed `ref.is_null` translation constant propagation issue. [#1189]
- Fixed invalid overwrite of preserved local register. [#1177]
- Removed faulty `br_table` optimization.
    - [Link to Commit](https://github.com/wasmi-labs/wasmi/commit/a646d27a4d69e73dffb30bf706bfb394dfa6a27f)
- Fix a few `clippy` warnings.

[#1177]: https://github.com/wasmi-labs/wasmi/pull/1177
[#1189]: https://github.com/wasmi-labs/wasmi/pull/1189

## `0.36.0` - 2024-07-24

### Added

- Added support for the official Wasm C-API. (https://github.com/wasmi-labs/wasmi/pull/1009)
  - This allows to use Wasmi from any program that can interface with C code.
  - The `wasmi_c_api_impl` crate allows to use Wasmi via the Wasm C-API from Rust code.
- Added `Instance::new` API. (https://github.com/wasmi-labs/wasmi/pull/1134)
  - This was mainly needed to support the Wasm C-API.
  - The new API offers a more low-level way for Wasm module instantiation
    that may be more efficient for certain use cases.
- Added `Clone` implementation for `Module`. (https://github.com/wasmi-labs/wasmi/pull/1130)
  - This was mainly needed to support the Wasm C-API.

### Changed

- The store fuel API now returns `Error` instead of `FuelError`. (https://github.com/wasmi-labs/wasmi/pull/1131)
  - This was needed to support the Wasm C-API.
  - The `FuelError` is still accessible via the `Error::kind` method.

## `0.35.0` - 2024-07-11

### Fixed

- Fixed a dead-lock that prevented users from compiling Wasm modules in host functions
  called from Wasmi's executor. (https://github.com/wasmi-labs/wasmi/pull/1122)
    - This was a very long-standing bug in the Wasmi interpreter and it is now finally closed.
    - Note that this regressed performance of call-intense workloads by roughly 5-10%.
      Future work is under way to hopefully fix these regressions.
    - Before this fix, users had to use a work-around using resumable function calls to
      cirumvent this issue which is no longer necessary, fortunately.

### Internals

- Add `CodeMap::alloc_funcs` API and use it when compiling Wasm modules. (https://github.com/wasmi-labs/wasmi/pull/1125)
    - This significantly improved performance for lazily compiling
      Wasm modules (e.g.  via `Module::new`) by up to 23%.

## `0.34.0` - 2024-07-08

### Added

- Allows Wasmi CLI to be installed with locked dependencies. ([#1096])
    - This can be done as follows: `cargo install --locked wasmi_cli`

### Fixed

- Allow Wasm module instantiation in host functions called from Wasmi's executor. ([#1116])

### Changed

- Limit number of parameter and result types in `FuncType` to 1000, each. ([#1116])

### Dev. Note

- Significantly improved and Wasmi's CI and made it a lot faster.
    - Multi PR effort: [#1098], [#1100], [#1104]
- Refactored and cleaned-up call based and Rust sourced Wasmi benchmarks.
    - Call-based Benchmarks: [#1102], [#1113]
    - Rust-sourced Benchmarks: [#1107], [#1108], [#1109], [#1111], [#1115]

[#1096]: https://github.com/wasmi-labs/wasmi/pull/1096
[#1098]: https://github.com/wasmi-labs/wasmi/pull/1098
[#1100]: https://github.com/wasmi-labs/wasmi/pull/1100
[#1102]: https://github.com/wasmi-labs/wasmi/pull/1102
[#1104]: https://github.com/wasmi-labs/wasmi/pull/1104
[#1107]: https://github.com/wasmi-labs/wasmi/pull/1107
[#1108]: https://github.com/wasmi-labs/wasmi/pull/1108
[#1109]: https://github.com/wasmi-labs/wasmi/pull/1109
[#1111]: https://github.com/wasmi-labs/wasmi/pull/1111
[#1113]: https://github.com/wasmi-labs/wasmi/pull/1113
[#1115]: https://github.com/wasmi-labs/wasmi/pull/1115
[#1116]: https://github.com/wasmi-labs/wasmi/pull/1116

## `0.33.1` - 2024-07-01

### Added

- Added `Error` trait impls for all Wasmi error types impleemnting `Display`. (https://github.com/wasmi-labs/wasmi/pull/1089)
    - Contributed by [kajacx](https://github.com/kajacx).

### Fixed

- Fixed compilation for Rust versions <1.78. (https://github.com/wasmi-labs/wasmi/pull/1093)
- Fixed nightly `clippy` warning about `map_err`. (https://github.com/wasmi-labs/wasmi/pull/1094)

## `0.33.0` - 2024-06-24

### Added

- Added support for Wasm custom sections processing. (https://github.com/wasmi-labs/wasmi/pull/1085)
    - It is now possible to query name and data of Wasm custom sections of a `Module`.
    - Use the new `Config::ignore_custom_sections` flag to disable this functionality.
- Added `Config::ignore_custom_sections` flag to disable processing custom sections if this is unwanted. (https://github.com/wasmi-labs/wasmi/pull/1085)
- Add `Memory::{data_ptr, data_size, size}` methods. (https://github.com/wasmi-labs/wasmi/pull/1082)
- Added a Wasmi usage guide documentation. (https://github.com/wasmi-labs/wasmi/pull/1072)
    - Link: https://github.com/wasmi-labs/wasmi/blob/master/docs/usage.md

### Changed

- Optimized the Wasmi executor in various ways.
    - In summary the Wasmi executor now more optimally caches the currently used
      Wasm instance and optimizes access to instance related data.
      In particular access to the default linear memory bytes as well as the value of
      the global variable at index 0 (often used as shadow stack pointer) are more efficient.
    - The following PRs are part of this effort:
        - https://github.com/wasmi-labs/wasmi/pull/1059
        - https://github.com/wasmi-labs/wasmi/pull/1062
        - https://github.com/wasmi-labs/wasmi/pull/1068
        - https://github.com/wasmi-labs/wasmi/pull/1069
        - https://github.com/wasmi-labs/wasmi/pull/1065
        - https://github.com/wasmi-labs/wasmi/pull/1075
        - https://github.com/wasmi-labs/wasmi/pull/1076
- Changed `Memory::grow` signature to mirror Wasmtime's `Memory::grow` method. (https://github.com/wasmi-labs/wasmi/pull/1082)

### Removed

- Removed `Memory::current_pages` method. (https://github.com/wasmi-labs/wasmi/pull/1082)
    - Users should use the new `Memory::size` method instead.

## `0.32.3` - 2024-06-06

### Fixed

- Fix overlapping reuse of local preservation slots. (https://github.com/wasmi-labs/wasmi/pull/1057)
    - Thanks again to [kaiavintr](https://github.com/kaiavintr) for reporting the bug.

## `0.32.2` - 2024-06-03

### Fixed

- Refine and generalize the fix for v0.32.1. (https://github.com/wasmi-labs/wasmi/pull/1054)

## `0.32.1` - 2024-06-03

### Fixed

- Fixes a miscompilation when merging two copy instructions where the result of the first copy is also the input to the second copy and vice versa. (https://github.com/wasmi-labs/wasmi/pull/1052)
    - Thanks to [kaiavintr](https://github.com/kaiavintr) for reporting the bug.

## `0.32.0` - 2024-05-28

**Note:**

- This release is the culmination of months of research, development and QA
  with a new execution engine utilizing register-based IR at its core boosting
  both startup and execution performance to new levels for the Wasmi interpreter.
- This release is accompanied with [an article](https://wasmi-labs.github.io/blog/) that presents some of the highlights.

### Added

- Added a new execution engine based on register-based bytecode. (https://github.com/wasmi-labs/wasmi/pull/729)
    - The register-based Wasmi `Engine` executes roughly 80-100% faster and
      compiles roughly 30% slower according to benchmarks conducted so far.
- Added `Module::new_unchecked` API. (https://github.com/wasmi-labs/wasmi/pull/829)
    - This allows to compile a Wasm module without Wasm validation which can be useful
      when users know that their inputs are valid Wasm binaries.
    - This improves Wasm compilation performance for faster startup times by roughly 10-20%.
- Added Wasm compilation modes. (https://github.com/wasmi-labs/wasmi/pull/844)
    - When using `Module::new` Wasmi eagerly compiles Wasm bytecode into Wasmi bytecode
      which is optimized for efficient execution. However, this compilation can become very
      costly especially for large Wasm binaries.
    - The solution to this problem is to introduce new compilation modes, namely:
      - `CompilationMode::Eager`: Eager compilation, what Wasmi did so far. (default)
      - `CompilationMode::LazyTranslation`: Eager Wasm validation and lazy Wasm translation.
      - `CompilationMode::Lazy`: Lazy Wasm validation and translation.
    - Benchmarks concluded that
      - `CompilationMode::LazyTanslation`: Usually improves startup performance by a factor of 2 to 3.
      - `CompilationMode::Lazy`: Usually improves startup performance by a factor of up to 27.
    - Note that `CompilationMode::Lazy` can lead to partially validated Wasm modules
      which can introduce non-determinism when using different Wasm implementations.
      Therefore users should know what they are doing when using `CompilationMode::Lazy` if this is a concern.
    - Enable lazy Wasm compilation with:
      ```rust
      let mut config = wasmi::Config::default();
      config.compilation_mode(wasmi::CompilationMode::Lazy);
      ```
    - When `CompilationMode::Lazy` or `CompilationMode::LazyTranslation` and fuel metering is enabled
      the first function access that triggers compilation (and validation) will charge fuel respective
      to the number of bytes of the Wasm function body. (https://github.com/wasmi-labs/wasmi/pull/876)
- Added non-streaming Wasm module compilation. (https://github.com/wasmi-labs/wasmi/pull/1035)
    - So far Wasmi only offered a streaming Wasm module compilation API, however most users
      probably never really needed that. So starting from this version both `Module::new` and
      `Module::new_unchecked` are now non-streaming with insane performance improvements of up
      to 80% in certain configurations.
    - For streaming Wasm module users we added `Module::new_streaming` and `Module::new_streaming_unchecked` APIs.
- Added `Module::validate` API. (https://github.com/wasmi-labs/wasmi/pull/840)
    - This allows to quickly check if a Wasm binary is valid according to a Wasmi `Engine` config.
    - Note that this does not translate the Wasm and thus `Module::new` or `Module::new_unchecked`
      might still fail due to translation errors.
- CLI: Added `--compilation-mode` argument to enable lazy Wasm compilation. (https://github.com/wasmi-labs/wasmi/pull/849)
- Added `--verbose` mode to Wasmi CLI by @tjpalmer. (https://github.com/wasmi-labs/wasmi/pull/957)
    - By default Wasmi CLI no longer prints messages during execution.
- Added `Memory::new_static` constructor by @Ddystopia. (https://github.com/wasmi-labs/wasmi/pull/939)
    - This allows to construct a Wasm `Memory` from a static byte array
      which is especially handy for certain embedded use cases.
- Added `LinkerBuilder` type. (https://github.com/wasmi-labs/wasmi/pull/989)
    - Using `LinkerBuilder` to create new `Linker`s with the same set of host functions is a lot more
      efficient than creating those `Linker`s the original way. However, the initial `LinkerBuilder`
      construction will be as inefficient as building up a `Linker` previously.
- Added `EnforcedLimits` configuration option to `Config`. (https://github.com/wasmi-labs/wasmi/pull/985)
    - Some users want to run Wasm binaries in a specially restricted or limited mode.
      For example this mode limits the amount of functions, globals, tables etc. can be defined
      in a single Wasm module.
      With this change they can enable this new strict mode using
      ```rust
      let mut config = wasmi::Config::default();
      config.enforced_limits(wasmi::EnforcedLimits::strict());
      ```
      In future updates we might relax this to make `EnforcedLimits` fully customizable.
- Added `EngineWeak` constructed via `Engine::weak`. (https://github.com/wasmi-labs/wasmi/pull/1003)
    - This properly mirrors the Wasmtime API and allows users to store weak references to the `Engine`.
- Added `no-hash-maps` crate feature to the `wasmi` crate. (https://github.com/wasmi-labs/wasmi/pull/1007)
    - This tells the `wasmi` crate to avoid using hash based data structures which can be beneficial for
      running Wasmi in some embedded environments such as `wasm32-unknown-unknown` that do not support
      random sources and thus are incapable to spawn hash maps that are resilient to malicious actors.
    - Note that Wasmi has always avoided using hash map based data structures prior to this change so
      not enabling this new crate feature kind of acts as an optimization.
- Added `Default` implementation for `Store<T> where T: Default`. (https://github.com/wasmi-labs/wasmi/pull/1031)
    - This mostly serves as a convenient way to create a minimal Wasmi setup.
- Added `WasmTy` implementations for `f32` and `f64` Rust primitives. (https://github.com/wasmi-labs/wasmi/pull/1031)
    - This is convenience for `Linker::func_wrap` calls that take those primitives as arguments.
      Before this change users had to use `F32` and `F64` instead which is a bit cumbersome.

### Changed

- Minimum Rust version set to 1.77. (https://github.com/wasmi-labs/wasmi/pull/961)
- CLI: Enabled Wasm `tail-calls` and `extend-const` proposals by default. (https://github.com/wasmi-labs/wasmi/pull/849)
    - We expect those Wasm proposals to be stabilized very soon so we feel safe to enable them by default already.
- Improved `Debug` and `Display` impls for NaNs of Wasm `f32` and `f64` values.
  - They now show `nan:0x{bytes}` where `{bytes}` is their respective raw bytes.
- Implement `Sync` for `ResumableInvocation` and `TypedResumableInvocation`. (https://github.com/wasmi-labs/wasmi/pull/870)
- Properly mirror Wasmtime's fuel API. (https://github.com/wasmi-labs/wasmi/pull/1002)
- Renamed some Wasmi items to improve its Wasmtime mirroring. (https://github.com/wasmi-labs/wasmi/pull/1011)
- Improved Wasmtime API mirror for Store fuel. (https://github.com/wasmi-labs/wasmi/pull/1002)
- Enabled `Config::tail_call` and `Config::extended_const` by default. (https://github.com/wasmi-labs/wasmi/pull/1031)
    - Those Wasm proposals have been moved to phase 4 for many months now.

### Removed

- Removed the stack-machine bytecode based Wasmi `Engine` backend. (https://github.com/wasmi-labs/wasmi/pull/818)
    - The new register-based bytecode based Wasmi `Engine` is more promising
      and the Wasmi team does not want to maintain two different engine backends.
- Removed `FuelConsumptionMode` from `Config`. (https://github.com/wasmi-labs/wasmi/pull/877)
    - `FuelConsumptionMode` was required to differentiate between lazy and eager fuel consumption.
      This was necessary due to how lazy fuel consumption was implemented in that it would pre-charge
      for instruction execution were the exact amount of required fuel was not possible to determine
      at compilation time. Examples are `memory.grow` and `table.copy` instructions. The linked PR
      improved lazy fuel consumption to no longer pre-charge and instead pre-check if the operation
      is going to succeed and only charge fuel in that case.

### Dev. Note

- Added execution fuzzing and differential fuzzing.
    - PRs: https://github.com/wasmi-labs/wasmi/pull/832, https://github.com/wasmi-labs/wasmi/pull/833
    - Both fuzzing strategies are applied on each commit in our CI pipeline.
- Updated CI jobs to use `dtolnay/rust-toolchain` instead of `actions-rs` because the latter was deprecated. (https://github.com/wasmi-labs/wasmi/pull/842)

## `0.31.0` - 2023-07-31

### Added

- Added `ResourceLimiter` API known from Wasmtime. (https://github.com/wasmi-labs/wasmi/pull/737)
  - This API allows to limit growable Wasm resources such as Wasm tables and linear memories.
  - Special thanks to [Graydon Hoare](https://github.com/graydon) for contributing this feature!

### Fixes

- Fixed a bug were `Module::len_globals` internal API returned length of linear memories instead. (https://github.com/wasmi-labs/wasmi/pull/741)

### Changed

- Removed `intx` crate dependency. (https://github.com/wasmi-labs/wasmi/pull/727)
  - The dependence on the `intx` crate was accidental and not really required at any time.
- Optimized `f64.const` instructions for `f64` constant values that can losslessly be encoded as 32-bit `f32` value. (https://github.com/wasmi-labs/wasmi/pull/746)

### Dev. Note

- We now publish and record graphs of benchmarks over time. (https://github.com/wasmi-labs/wasmi/pull/740)
  - This allows Wasmi developers to better inspect performance changes over longer periods of time.
- Updated dev. dependencies:
  - `criterion 0.4.0` -> `0.5.0`
  - `wast 0.52.0` -> `0.62.0`

## `0.30.0` - 2023-05-28

### Changed

- Optimized Wasmi bytecode memory consumption. (https://github.com/wasmi-labs/wasmi/pull/718)
  - This reduced the memory consumption of Wasmi bytecode by organizing the instructions
    into so-called instruction words, effectively reducing the amount of bytes required per
    Wasmi instruction 16 bytes to 8 bytes.
    There was an experiment with 4 bytes but experiments confirmed that 8 bytes per instruction
    word was the sweetspot for Wasmi execution and translation performance.
  - This did not affect execution performance too much but we saw performance improvements
    for translation from Wasm to Wasmi bytecode by roughly 15-20%.
- Optimized `call` and `return_call` for Wasm module internal calls. (https://github.com/wasmi-labs/wasmi/pull/724)
  - Wasmi bytecode now differentiates between calls to Wasm module internal functions
    and imported functions which allows the Wasmi bytecode executor to perform the common
    internal calls more efficiently.
  - This led to an execution performance improvement across the board but especially for
    call intense workloads of up to 30% in some test cases.

## `0.29.0` - 2023-03-20

### Added

- Added support for `extended-const` Wasm proposal. (https://github.com/wasmi-labs/wasmi/pull/707)
- Added fuel consumption modes. (https://github.com/wasmi-labs/wasmi/pull/706)
  - This allows eager and lazy fuel consumption modes to be used which
    mainly affects bulk operations such as `table.copy` and `memory.grow`.
    Eager fuel consumption always consumes fuel before a bulk operation for the
    total amount independent of success or failure of the operation whereras
    lazy fuel consumption only consumes fuel for successful executions.

### Changed

- Normalize fuel costs of all instructions. (https://github.com/wasmi-labs/wasmi/pull/705)
  - With this change most instructions cost roughly 1 fuel upon execution.
    This is more similar to how Wasmtime deals with fuel metered instruction costs.
    Before this change Wasmi tried to have fuel costs that more closely mirror
    the computation intensity of the respective instruction according to benchmarks.

## `0.28.0` - 2023-03-01

### Added

- Added support for the `tail-call` Wasm proposal. (https://github.com/wasmi-labs/wasmi/pull/683)
- Added support for `Linker` defined host functions. (https://github.com/wasmi-labs/wasmi/pull/692)
  - Apparently this PR introduced some performance wins for the Wasm target according to our tests.
    This information shall be taken with a grain of salt since we are not sure why those performance
    improvement occured since the PR's functionality is orthogonal to Wasm engine performance.
  - Required precursor refactoring PR: https://github.com/wasmi-labs/wasmi/pull/681

[`tail-call`]: https://github.com/WebAssembly/tail-call

### Changed

- The `wasmi_wasi` crate now more closely mirrors the `wasmtime_wasi` crate API. (https://github.com/wasmi-labs/wasmi/pull/700)

### Internal

- Refactor the Wasmi Wasm engine to handle Wasm calls and returns in its core. [(#694)]
  - This improved performance of Wasm function calls significantly at the cost of host function call performance.
  - Also this seemed to have impacts Wasm target performance quite positively, too.
- The `Store` now handles Wasm functions and host functions separately. (https://github.com/wasmi-labs/wasmi/pull/686)
  - This allows to store Wasm functions into the `StoreInner` type which was an important
    step towards the major refactoring in [(#694)]
  - It was expected that host function call performance would degrade by this PR but our tests
    actually showed that the opposite was true and Wasm target performance was improved overall.
- Introduce `ValueStackPtr` abstraction for the Wasmi engine core. (https://github.com/wasmi-labs/wasmi/pull/688)
  - This change significantly improved performance especially on the Wasm target according to our tests.
- Optimize `memory.{load,store}` when reading or writing single bytes. (https://github.com/wasmi-labs/wasmi/pull/689)
  - The performance wins were more modest than we hoped but still measurable.
- Use `StoreContextMut<T>` instead of `impl AsContextMut` in the Wasmi engine core. (https://github.com/wasmi-labs/wasmi/pull/685)
  - This is a simple refactoring with the goal to make the Rust compiler have a simpler job at
    optimizing certain functions in the engine's inner workings since `StoreContextMut` provides
    more information to the compiler.

[(#694)]: https://github.com/wasmi-labs/wasmi/pull/694

## `0.27.0` - 2023-02-14

### Added

- Added support for fuel metering in the Wasmi CLI. (https://github.com/wasmi-labs/wasmi/pull/679)
  - Users can now specify an amount of fuel via `--fuel N` to commit for the execution.
    Upon success the Wasmi CLI will display the total amount of consumed and remaining fuel.

### Fixed

- Fixed a bug that Wasmi CLI did not preserve the WASI exit status. (https://github.com/wasmi-labs/wasmi/pull/677)
  - Thanks to [YAMAMOTO Takashi @yamt](https://github.com/yamt) for reporting the issue.
- The Wasmi CLI now properly displays exported functions if `--invoke x` was provided and `x` was not found. (https://github.com/wasmi-labs/wasmi/pull/678)
- Applied minor fixes to `Config` docs. (https://github.com/wasmi-labs/wasmi/pull/673)

### Changed

- Defer charging fuel for costly bulk `memory` and bulk `table` operations. (https://github.com/wasmi-labs/wasmi/pull/676)
  - Note that the check to assert that enough fuel is provided for these costly
    operation is still happening before the actual computation and only the charging
    is deferred to after a successful run. The reason behind this is that all the affected
    operations fail fast and therefore should not cost lots of fuel in case of failure.

## `0.26.1` - 2023-02-13

### Fixed

- Fixed a bug where resuming a resumable function from a host function with more outputs than
  inputs could lead to incorrect behavior or runtime panics. (https://github.com/wasmi-labs/wasmi/pull/671)
    - Thanks to [Pierre Krieger (tomaka)](https://github.com/tomaka) for reporting and crafting an initial minimal test case.

## `0.26.0` - 2023-02-11

### Added

- Wasmi CLI: Add WASI support. (https://github.com/wasmi-labs/wasmi/pull/597)
  - Big shoutout to [Onigbinde Oluwamuyiwa Elijah](https://github.com/OLUWAMUYIWA) for contributing this to Wasmi!
- Add built-in support for fuel metering. (https://github.com/wasmi-labs/wasmi/pull/653)
  - This allows to control the runtime of Wasm executions in a deterministic fasion
    effectively avoiding the halting problem by charging for executed instructions.
    Not using the feature will not affect the execution efficiency of Wasmi for users.
- Add `Pages::checked_sub` method. (https://github.com/wasmi-labs/wasmi/pull/660)
- Add `Func::new` constructor. (https://github.com/wasmi-labs/wasmi/pull/662)
  - This allows to create `Func` instances from closures without statically known types.

### Changed

- Update to `wasmparser-nostd` version `0.100.1`. (https://github.com/wasmi-labs/wasmi/pull/666)

### Internal

- Clean up and reorganization of the `wasmi_cli` crate. (https://github.com/wasmi-labs/wasmi/pull/655)
- Refactoring of internal host call API. (https://github.com/wasmi-labs/wasmi/pull/664)

## `0.25.0` - 2023-02-04

### Added

- Added `Config::floats` option to enable or disable Wasm float operators during Wasm validation.
- `Trap::downcast_mut` and `Trap::downcast` methods. (https://github.com/wasmi-labs/wasmi/pull/650)
  - This helps users to downcast into `T: HostError`.
- Added `WasmType` impls for `FuncRef` and `ExternRef` types. (https://github.com/wasmi-labs/wasmi/pull/642)
  - This allows `FuncRef` and `ExternRef` instances to be used in `TypedFunc` parameters and results.

### Removed

- Removed from `From` impls from `wasmparser-nostd` types to Wasmi types.
  - For example `From<wasmparser::FuncType> for wasmi::FuncType` got removed.

### Changed

- Update the `wasmparser-nostd` dependency from version `0.91.0` to `0.99.0`. (https://github.com/wasmi-labs/wasmi/pull/640)
- The `Trap` type is no longer `Clone`. (https://github.com/wasmi-labs/wasmi/pull/650)

### Internal

- Resolved plenty of technical debt and improved structure of the Wasmi crate.
  - PRs: https://github.com/wasmi-labs/wasmi/pull/648, https://github.com/wasmi-labs/wasmi/pull/647, https://github.com/wasmi-labs/wasmi/pull/646, https://github.com/wasmi-labs/wasmi/pull/645, https://github.com/wasmi-labs/wasmi/pull/644, https://github.com/wasmi-labs/wasmi/pull/641

## `0.24.0` - 2023-01-31

### Added

- Added support for the [`bulk-memory`] Wasm proposal. (https://github.com/wasmi-labs/wasmi/pull/628)
- Added support for the [`reference-types`] Wasm proposal. (https://github.com/wasmi-labs/wasmi/pull/635)
- Added `ValueType::{is_ref, is_num`} methods. (https://github.com/wasmi-labs/wasmi/pull/635)
- Added `Value::{i32, i64, f32, f64, externref, funcref}` accessor methods to `Value`.

[`bulk-memory`]: https://github.com/WebAssembly/bulk-memory-operations
[`reference-types`]: https://github.com/WebAssembly/reference-types

### Fixed

- Fix a bug with `Table` and `Memory` imports not respecting the current size. (https://github.com/wasmi-labs/wasmi/pull/635)
  - This sometimes led to the problem that valid `Table` and `Memory` imports
    could incorrectly be rejected for having an invalid size for the subtype check.
  - This has been fixed as part of the [`reference-types`] Wasm proposal implementation.

### Changed

- Use more references in places to provide the compiler with more optimization opportunities. (https://github.com/wasmi-labs/wasmi/pull/634)
  - This led to a speed-up across the board for Wasm targets of about 15-20%.
- Move the `Value` type from `wasmi_core` to Wasmi. (https://github.com/wasmi-labs/wasmi/pull/636)
  - This change was necessary in order to support the [`reference-types`] Wasm proposal.
- There has been some consequences from implementing the [`reference-types`] Wasm proposal which are listed below:
  - The `Value` type no longer implements `Copy` and `PartialEq`.
  - The `From<&Value> for UntypedValue` impl has been removed.
  - Remove some `From` impls for `Value`.
  - Moved some `Display` impls for types like `FuncType` and `Value` to the `wasmi_cli` crate.
  - Remove the `try_into` API from the `Value` type.
    - Users should use the new accessor methods as in the Wasmtime API.

### Internal

- Update `wast` dependency from version `0.44` to `0.52`. (https://github.com/wasmi-labs/wasmi/pull/632)
- Update the Wasm spec testsuite to the most recent commit: `3a04b2cf9`
- Improve error reporting for the internal Wasm spec testsuite runner.
  - It will now show proper span information in many more cases.

## `0.23.0` - 2023-01-19

> **Note:** This is the Wasmtime API Compatibility update.

### Added

- Add `Module::get_export` method. (https://github.com/wasmi-labs/wasmi/pull/617)

### Changed

- Removed `ModuleError` export from crate root. (https://github.com/wasmi-labs/wasmi/pull/618)
  - Now `ModuleError` is exported from `crate::errors` just like all the other error types.
- Refactor and cleanup traits underlying to `IntoFunc`. (https://github.com/wasmi-labs/wasmi/pull/620)
  - This is only the first step in moving closer to the Wasmtime API traits.
- Mirror Wasmtime API more closely. (https://github.com/wasmi-labs/wasmi/pull/615, https://github.com/wasmi-labs/wasmi/pull/616)
  - Renamed `Caller::host_data` method to `Caller::data`.
  - Renamed `Caller::host_data_mut` method to `Caller::data_mut`.
  - Add `Extern::ty` method and the `ExternType` type.
  - Rename `ExportItem` to `ExportType`:
    - Rename the `ExportItem::kind` method to `ty` and return `ExternType` instead of `ExportItemKind`.
    - Remove the no longer used `ExportItemKind` entirely.
  - The `ExportsIter` now yields items of the new type `Export` instead of pairs of `(&str, Extern)`.
  - Rename `ModuleImport` to `ImportType`.
    - Rename `ImportType::item_type` to `ty`.
    - Rename `ImportType::field` to `name`.
    - Properly forward `&str` lifetimes in `ImportType::{module, name}`.
    - Replace `ModuleImportType` by `ExternType`.
  - Add new convenience methods to `Instance`:
    - `Instance::get_func`
    - `Instance::get_typed_func`
    - `Instance::get_global`
    - `Instance::get_table`
    - `Instance::get_memory`
  - Rename getters for querying types of runtime objects:
    - `Func::func_type` => `Func::ty`
    - `Global::global_type` => `Global::ty`
    - `Table::table_type` => `Table::ty`
    - `Memory::memory_type` => `Memory::ty`
    - `Value::value_type` => `Value::ty`
  - Remove `Global::value_type` getter.
    - Use `global.ty().content()` instead.
  - Remove `Global::is_mutable` getter.
    - Use `global.ty().mutability().is_mut()` instead.
  - Rename `Mutability::Mutable` to `Var`.
  - Add `Mutability::is_mut` getter.
    - While this API is not included in Wasmtime it is a useful convenience method.
  - Rename `TableType::initial` method to `minimum`.
  - Rename `Table::len` method to `size`.
  - `Table` and `TableType` now operate on `u32` instead of `usize` just like in Wasmtime.
    - This affects `Table::{new, size, set, get, grow}` methods and `TableType::{new, minimum, maximum}` methods and their users.

## `0.22.0` - 2023-01-16

### Added

- Add missing `TypedFunc::call_resumable` API. (https://github.com/wasmi-labs/wasmi/pull/605)
  - So far resumable calls were only available for the `Func` type.
    However, there was no technical reason why it was not implemented
    for `TypedFunc` so this mirrored API now exists.
  - This also cleans up rough edges with the `Func::call_resumable` API.

### Changed

- Clean up the `wasmi_core` crate API. (https://github.com/wasmi-labs/wasmi/pull/607, https://github.com/wasmi-labs/wasmi/pull/608, https://github.com/wasmi-labs/wasmi/pull/609)
  - This removes plenty of traits from the public interface of the crate
    which greatly simplifies the API surface for users.
  - The `UntypedValue` type gained some new methods to replace functionality
    that was provided in parts by the removed traits.
- The Wasmi crate now follows the Wasmtime API a bit more closely. (https://github.com/wasmi-labs/wasmi/pull/613)
  - `StoreContext` new methods:
    - `fn engine(&self) -> &Engine`
    - `fn data(&self) -> &T` 
  - `StoreContextMut` new methods:
    - `fn engine(&self) -> &Engine`
    - `fn data(&self) -> &T` 
    - `fn data_mut(&mut self) -> &mut T`
  - Renamed `Store::state` method to `Store::data`.
  - Renamed `Store::state_mut` method to `Store::data_mut`.
  - Renamed `Store::into_state` method to `Store::into_data`.
### Internal

- The `Store` and `Engine` types are better decoupled from their generic parts. (https://github.com/wasmi-labs/wasmi/pull/610, https://github.com/wasmi-labs/wasmi/pull/611)
  - This might reduce binary bloat and may have positive effects on the performance.
    In fact we measured significant performance improvements on the Wasm target.

## `0.21.0` - 2023-01-04

### Added

- Add support for resumable function calls. (https://github.com/wasmi-labs/wasmi/pull/598)
  - This feature allows to resume a function call upon encountering a host trap.
- Add support for concurrently running function executions using a single Wasmi engine.
  - This feature also allows to call Wasm functions from host functions. (https://github.com/wasmi-labs/wasmi/pull/590)
- Add initial naive WASI support for Wasmi using the new `wasmi_wasi` crate. (https://github.com/wasmi-labs/wasmi/pull/557)
  - Special thanks to [Onigbinde Oluwamuyiwa Elijah](https://github.com/OLUWAMUYIWA) for carrying the WASI support efforts!
  - Also thanks to [Yuyi Wang](https://github.com/Berrysoft) for testing and improving initial WASI support. (https://github.com/wasmi-labs/wasmi/pull/592, https://github.com/wasmi-labs/wasmi/pull/571, https://github.com/wasmi-labs/wasmi/pull/568)
  - **Note:** There is ongoing work to integrate WASI support in `wasmi_cli` so that the Wasmi CLI will then
              be able to execute arbitrary `wasm-wasi` files out of the box in the future.
- Add `Module::imports` that allows to query Wasm module imports. (https://github.com/wasmi-labs/wasmi/pull/573, https://github.com/wasmi-labs/wasmi/pull/583)

### Fixed

- Fix a bug that imported linear memories and tables were initialized twice upon instantiation. (https://github.com/wasmi-labs/wasmi/pull/593)
- The Wasmi CLI now properly hints for file path arguments. (https://github.com/wasmi-labs/wasmi/pull/596)

### Changed

- The `wasmi::Trap` type is now more similar to Wasmtime's `Trap` type. (https://github.com/wasmi-labs/wasmi/pull/559)
- The `wasmi::Store` type is now `Send` and `Sync` as intended. (https://github.com/wasmi-labs/wasmi/pull/566)
- The Wasmi CLI now prints exported functions names if the function name CLI argument is missing. (https://github.com/wasmi-labs/wasmi/pull/579)
- Improve feedback when running a Wasm module without exported function using Wasmi CLI. (https://github.com/wasmi-labs/wasmi/pull/584)

## `0.20.0` - 2022-11-04

### Added

- Contribution documentation about fuzz testing. (https://github.com/wasmi-labs/wasmi/pull/529)

### Removed

- Removed some deprecated functions in the `wasmi_core` crate. (https://github.com/wasmi-labs/wasmi/pull/545)

### Fixed

- Fixed a critical performance regression introduced in Rust 1.65. (https://github.com/wasmi-labs/wasmi/pull/518)
  - While the PR's main job was to clean up some code it was found out that it
    also fixes a critical performance regression introduced in Rust 1.65.
  - You can read more about this performance regression [in this thread](https://github.com/rust-lang/rust/issues/102952).

### Changed

- Fixed handling of edge cases with respect to Wasm linear memory. (https://github.com/wasmi-labs/wasmi/pull/449)
  - This allows for Wasmi to properly setup and use linear memory instances of up to 4GB.
- Optimize and improve Wasm instantiation. (https://github.com/wasmi-labs/wasmi/pull/531)
- Optimize `global.get` of immutable non-imported globals. (https://github.com/wasmi-labs/wasmi/pull/533)
  - Also added a benchmark test for this. (https://github.com/wasmi-labs/wasmi/pull/532)

### Internal

- Implemented miscellaneous improvements to our CI system.
  - https://github.com/wasmi-labs/wasmi/pull/539 (and more)
- Miscellaneous clean ups in `wasmi_core` and Wasmi's executor.
  - https://github.com/wasmi-labs/wasmi/pull/542 https://github.com/wasmi-labs/wasmi/pull/541
  https://github.com/wasmi-labs/wasmi/pull/508 https://github.com/wasmi-labs/wasmi/pull/543

## `0.19.0` - 2022-10-20

### Fixed

- Fixed a potential undefined behavior as reported by the `miri` tool
  with respect to its experimental stacked borrows. (https://github.com/wasmi-labs/wasmi/pull/524)

### Changed

- Optimized Wasm to Wasmi translation phase by removing unnecessary Wasm
  validation type checks. (https://github.com/wasmi-labs/wasmi/pull/527)
    - Speedups were in the range of 15%.
- `Linker::instantiate` now takes `&self` instead of `&mut self`. (https://github.com/wasmi-labs/wasmi/pull/512)
  - This allows users to easily predefine a linker and reused its definitions
    as shared resource.
- Fixed a bug were `Caller::new` was public. (https://github.com/wasmi-labs/wasmi/pull/514)
  - It is now a private method as it was meant to be.
- Optimized `TypedFunc::call` at slight cost of `Func::call`. (https://github.com/wasmi-labs/wasmi/pull/522)
  - For many parameters and return values the measured improvements are in the range of 25%.
    Note that this is only significant for a large amount of host to Wasm calls of small functions.

### Internal

- Added new benchmarks and cleaned up benchmarking code in general.
  - https://github.com/wasmi-labs/wasmi/pull/525
  https://github.com/wasmi-labs/wasmi/pull/526
  https://github.com/wasmi-labs/wasmi/pull/521
- Add `miri` testing to Wasmi CI (https://github.com/wasmi-labs/wasmi/pull/523)

## `0.18.1` - 2022-10-13

### Changed

- Optimize for common cases for branch and return instructions.
  (https://github.com/wasmi-labs/wasmi/pull/493)
    - This led to up to 10% performance improvement according to our benchmarks
      in some cases.
- Removed extraneous `S: impl AsContext` generic parameter from `Func::typed` method.
- Make `IntoFunc`, `WasmType` and `WasmRet` traits publicly available.
- Add missing impl for `WasmRet` for `Result<T, Trap> where T: WasmType`.
    - Without this impl it was impossible to provide closures to `Func::wrap`
      that returned `Result<T, Trap>` where `T: WasmType`, only `Result<(), Trap>`
      or `Result<(T,), Trap>` was possible before.

### Internal

- Added `wasmi_arena` crate which defines all internally used arena data structures.
  (https://github.com/wasmi-labs/wasmi/pull/502)
- Update to `clap 4.0` in `wasmi_cli`. (https://github.com/wasmi-labs/wasmi/pull/498)
- Many more improvements to our internal benchmarking CI.
  (https://github.com/wasmi-labs/wasmi/pull/494, https://github.com/wasmi-labs/wasmi/pull/501,
  https://github.com/wasmi-labs/wasmi/pull/506, https://github.com/wasmi-labs/wasmi/pull/509)

## `0.18.0` - 2022-10-02

### Added

- Added Contibution Guidelines and Code of Conduct to the repository. (https://github.com/wasmi-labs/wasmi/pull/485)

### Changed

- Optimized instruction dispatch in the Wasmi interpreter.
  (https://github.com/wasmi-labs/wasmi/pull/478, https://github.com/wasmi-labs/wasmi/pull/482)
  - This yielded combined speed-ups of ~20% across the board.
  - As a side effect we also refactored the way we compute branching offsets
    at Wasm module compilation time which improved performance of Wasm module
    compilation by roughly 5%.

### Internal

- Our CI now also benchmarks Wasmi when ran inside Wasmtime as Wasm.
  (https://github.com/wasmi-labs/wasmi/pull/483, https://github.com/wasmi-labs/wasmi/pull/487)
  - This allows us to optimize Wasmi towards Wasm performance more easily in the future.

## `0.17.0` - 2022-09-23

### Added

- Added `Memory::data_and_store_mut` API inspired by Wasmtime's API. (https://github.com/wasmi-labs/wasmi/pull/448)

### Changed

- Updated `wasmparser-nostd` dependency from `0.90.0` to `0.91.0`.
    - This improved performance of Wasm module compilation by ~10%.
- Updated `wasmi_core` from `0.3.0` to `0.4.0`.
- Optimized execution of several Wasm float to int conversion instructions. (https://github.com/wasmi-labs/wasmi/pull/439)
    - We measured a performance improvement of 6000% or in other words those
      instructions are now 60 times faster than before.
    - This allowed us to remove the big `num-rational` dependency from `wasmi_core`
      for some nice speed-ups in compilation time of Wasmi itself.
- Optimized `global.get` and `global.set` Wasm instruction execution. (https://github.com/wasmi-labs/wasmi/pull/427)
    - This improved performance of those instructions by up to 17%.
- Optimized Wasm value stack emulation. (https://github.com/wasmi-labs/wasmi/pull/459)
    - This improved performance of compute intense workloads by up to 23%.

### Internal

- Added automated continuous benchmarking to Wasmi. (https://github.com/wasmi-labs/wasmi/pull/422)
    - This allows us to have a more consistent overview over the performance of Wasmi.
- Updated `criterion` benchmarking framework to version `0.4.0`.
- Reuse allocations during Wasm validation and translation:
     - Wasm validation and translation combined. (https://github.com/wasmi-labs/wasmi/pull/462)
     - Wasm `br_table` translations. (https://github.com/wasmi-labs/wasmi/pull/440)
- Enabled more useful `clippy` lints for Wasmi and `wasmi_core`. (https://github.com/wasmi-labs/wasmi/pull/438)
- Reorganized the Wasmi workspace. (https://github.com/wasmi-labs/wasmi/pull/466)

## `0.16.0` - 2022-08-30

### Changed

- Update `wasmparser-nostd` dependency from version `0.83.0` -> `0.90.0`.
  [**Link:**](https://github.com/wasmi-labs/wasmi/commit/e9b0463817e277cd9daccca7e66e52e4fd147d8e)
    - This significantly improved Wasmi's Wasm parsing, validation and
      Wasm to Wasmi bytecode translation performance.

### Internal

- Transition to the new `wasmparser::VisitOperator` API.
  [**Link**](https://github.com/wasmi-labs/wasmi/commit/225c8224729661ea091e650e3278c4980bd1d405)
    - This again significantly improved Wasmi's Wasm parsing, validation and
      Wasm to Wasmi bytecode translation performance by avoiding many
      unnecessary unpredictable branches in the process.

## `0.15.0` - 2022-08-22

### Fixed

- Fixed bugs found during fuzzing the translation phase of Wasmi.
  [**Link**](https://github.com/wasmi-labs/wasmi/commit/43d7037745a266ece2baccd9e78f7d983dacbb93)
- Fix `Read` trait implementation for `no_std` compilations.
  [**Link**](https://github.com/wasmi-labs/wasmi/commit/baab359de955240fbb9c89ebbc369d7a6e6d8569)

### Changed

- Update to `wasmi_core` version `0.3.0`.
- Changed API of `wasmi::Config` in order to better reflect the API of
  `wasmtime::Config`.
- Refactor `Trap` type to be of pointer size which resulted in significant
  performance wins across the board especially for call intense work loads.
  [**Link**](https://github.com/wasmi-labs/wasmi/commit/4a5d113a11a0f0020491c2cc08dd195a184256f0)

### Removed

- Removed support for virtual memory based Wasm linear memory.
  We decided to remove support since benchmarks showed that our current
  implementation actually regresses performance compared to our naive
  `Vec` based implementation.
  [**Link**](https://github.com/wasmi-labs/wasmi/commit/10f8780a49b8cc8d8719e2b74089bf6848b8f982)

### Internal

- The `wasmi::Engine` now caches the bytes of the default linear memory for
  performance wins in `memory.store` and `memory.load` intense work loads.
  [**Link**](https://github.com/wasmi-labs/wasmi/commit/c0df344e970bcdd4c6ce25f64265c854a1239220)
- The Wasmi engine internals have been reorganized and modernised to improve
  performance on function call intense work loads. This resulted in performance
  improvements across the board.
  [**Link**](https://github.com/wasmi-labs/wasmi/commit/d789570b51effb3a0c397c2d4ea1dc03c5d76918)
- The Wasm to Wasmi bytecode translation now properly reuses heap allocations
  across function translation units which improved translation performance by
  roughly 10%.
  [**Link**](https://github.com/wasmi-labs/wasmi/commit/71a913fc508841b3b7f799c8e4406e1e48feb046)
- Optimized the Wasmi engine Wasm value stack implementation for significant
  performance wins across the board.
  [**Link**](https://github.com/wasmi-labs/wasmi/commit/3886d9190e89d44a701ad5cbbda0c7457feba510)
- Shrunk size of some internal identifier types for minor performance wins.
  [**Link**](https://github.com/wasmi-labs/wasmi/commit/3d544b82a5089ae4331024b1e6762dcb48a02898)
- Added initial naive fuzz testing for Wasm parsing, validation and Wasm to
  Wasmi bytecode translation.
  [**Link**](https://github.com/wasmi-labs/wasmi/commit/4d1f2ad6cbf07e61656185101bbd0bd5a941335f)

## `0.14.0` - 2022-07-26

### Added

- Added support for the following Wasm proposals:

    - [Import and export of mutable globals](https://github.com/WebAssembly/mutable-global)
    - [Non-trapping float-to-int conversions](https://github.com/WebAssembly/nontrapping-float-to-int-conversions)
    - [Sign-extension operators](https://github.com/WebAssembly/sign-extension-ops)
    - [Multi-value](https://github.com/WebAssembly/multi-value)

  We plan to support more Wasm proposals in the future.

### Changed

- Wasmi has been entirely redesigned and reimplemented.
  This work resulted in an entirely new API that is heavily inspired by
  the [Wasmtime API](https://docs.rs/wasmtime/0.39.1/wasmtime/),
  a brand new Wasm execution engine that performs roughly 30-40%
  better than the previous engine according to our benchmarks,
  the support of many Wasm proposals and Wasm parsing and validation
  using the battle tested [`wasmparser`](https://crates.io/crates/wasmparser)
  crate by the BytecodeAlliance.

  The new Wasmi design allows to reuse the Wasm execution engine
  resources instead of spinning up a new Wasm execution engine for every
  function call.

  **Note:** If you plan to use Wasmi it is of critical importance
  to compile Wasmi using the following Cargo `profile` settings:

  ```toml
  [profile.release]
  lto = "fat"
  codegen-units = 1
  ```

  If you do not use these profile settings you might risk regressing
  performance of Wasmi by up to 400%. You can read more about this
  issue [here](https://github.com/wasmi-labs/wasmi/issues/339).

### Removed

- Removed support for resuming function execution.
  We may consider to add this feature back into the new engine.
  If you are a user of Wasmi and want this feature please feel
  free to [open an issue](https://github.com/wasmi-labs/wasmi/issues)
  and provide us with your use case.

## `0.13.2` - 2022-09-20

### Fixed

- Support allocating 4GB of memory (https://github.com/wasmi-labs/wasmi/pull/452)

## `0.13.1` - 2022-09-20

**Note:** Yanked because of missing `wasmi_core` bump.

## `0.13.0` - 2022-07-25

**Note:** This is the last major release of the legacy Wasmi engine.
          Future releases are using the new Wasm execution engines
          that are currently in development.
          We may consider to publish new major versions of this Wasm engine
          as `wasmi-legacy` crate.

### Changed

- Update dependency: `wasmi-validation v0.4.2 -> v0.5.0`

## `0.12.0` - 2022-07-24

### Changed

- Wasmi now depends on the [`wasmi_core`](https://crates.io/crates/wasmi_core) crate.
- Deprecated `RuntimeValue::decode_{f32,f64}` methods.
    - **Reason**: These methods expose details about the `F32` and `F64` types.
                  The `RuntimeValue` type provides `from_bits` methods for similar purposes.
    - **Replacement:** Replace those deprecated methods with `F{32,64}::from_bits().into()` respectively.
- Refactor traps in Wasmi: [PR](https://github.com/wasmi-labs/wasmi/commit/cd59462bc946a52a7e3e4db491ac6675e3a2f53f)
    - This change also renames `TrapKind` to `TrapCode`.
    - The Wasmi crate now properly reuses the `TrapCode` definitions from the `wasmi_core` crate.
- Updated dependency:
    - `parity-wasm v0.42 -> v0.45`
    - `memory_units v0.3.0 -> v0.4.0`

### Internal

- Rename `RuntimeValue` to `Value` internally.
- Now uses `wat` crate dependency instead of `wabt` for reading `.wat` files in tests.
- Updated dev-dependencies:
    - `assert_matches: v1.1 -> v1.5`
    - `rand 0.4.2 -> 0.8.2`
- Fix some `clippy` warnings.

## `0.11.0` - 2022-01-06

### Fixed

- Make Wasmi traps more conformant with the Wasm specification. (https://github.com/wasmi-labs/wasmi/pull/300)
- Fixed a bug in `{f32, f64}_copysign` implementations. (https://github.com/wasmi-labs/wasmi/pull/293)
- Fixed a bug in `{f32, f64}_{min, max}` implementations. (https://github.com/wasmi-labs/wasmi/pull/295)

### Changed

- Optimized Wasm to host calls. (https://github.com/wasmi-labs/wasmi/pull/291)
    - In some artificial benchmarks we saw improvements of up to 42%!
- Introduce a more efficient `LittleEndianConvert` trait. (https://github.com/wasmi-labs/wasmi/pull/290)

### Internal

- Refactor and clean up benchmarking code and added more benchmarks.
    - https://github.com/wasmi-labs/wasmi/pull/299
    - https://github.com/wasmi-labs/wasmi/pull/298
- Apply some clippy suggestions with respect ot `#[must_use]`. (https://github.com/wasmi-labs/wasmi/pull/288)
- Improve Rust code formatting of imports.
- Improve debug impl of `ValueStack` so that only the live parts are printed.

## `0.10.0` - 2021-12-14

### Added

- Support for virtual memory usage on Windows 64-bit platforms.
    - Technically we now support the same set of platforms as the `region` crate does:
      https://github.com/darfink/region-rs#platforms

### Changed

- The Wasmi and `wasmi-validation` crates now both use Rust edition 2021.
- The `README` now better teaches how to test and benchmark the crate.
- Updated `num-rational` from version `0.2.2` -> `0.4.0`.

### Deprecated

- Deprecated `MemoryInstance::get` method.
    - Users are recommended to use `MemoryInstance::get_value` or `MemoryInstance::get_into`
      methods instead.

### Removed

- Removed support for virtual memory on 32-bit platforms.
    - Note that the existing support was supposedly not more efficient than the `Vec`
      based fallback implementation anyways due to technical design.
- Removed the `core` crate feature that previously has been required for `no_std` builds.
    - Now users only have to specify `--no-default-features` for a `no_std` build.

### Internal

- Fully deploy GitHub Actions CI and remove deprecated Travis based CI. Added CI jobs for:
    - Testing on Linux, MacOS and Windows
    - Checking docs and dead links in docs.
    - Audit crate dependencies for vulnerabilities.
    - Check Wasm builds.
    - File test coverage reports to codecov.io.

## `0.9.1` - 2021-09-23

### Changed

- Added possibility to forward `reduced_stack_buffers` crate feature to `parity-wasm` crate.

### Internal

- Added a default `rustfmt.toml` configuration file.
- Fixed some warnings associated to Rust edition 2021.
    - Note: The crate itself remains in Rust edition 2018.

## `0.9.0` - 2021-05-27

### Changed

- Updated `parity-wasm` from verion `0.41` to `0.42`.
- Bumped `wasmi-validation` from version `0.3.1` to `0.4.0`.
