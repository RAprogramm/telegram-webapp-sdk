# Vendored: minicov

This directory is a copy of [minicov] 0.3.9, taken from the published crate
(`cargo package` output, minus `.cargo_vcs_info.json`, `Cargo.toml.orig` and
`Cargo.lock`).

## Why it is here

WASM coverage is collected by `wasm-bindgen-test`, which pulls `minicov` under
`cfg(wasm_bindgen_unstable_test_coverage)` and pins it to exactly `=0.3.8`.
The LLVM profiling runtime that 0.3.8 vendors predates the LLVM current
nightlies instrument with: its `InstrProfData.inc` has no `UniformCounterPtr`
and no `OffloadDeviceWaveSize` field, so it walks the profile records the
compiler emitted with the wrong stride. The instrumented test binary links,
runs green in the browser, and dumps a profile holding a single function.

0.3.9 resyncs that runtime to `llvmorg-23.1.0-rc3` (see `c/llvm.diff`) and
reads the records correctly.

## Why the version says 0.3.8

Cargo only applies a `[patch.crates-io]` entry whose version satisfies the
requirement in the graph. `wasm-bindgen-test` asks for `=0.3.8`, so a patch
declaring `0.3.9` is dropped with "patch was not used in the crate graph".
The version field here therefore reads 0.3.8 while the contents are 0.3.9.

Everything else is upstream, unmodified, with one local addition:
`allow-undefined.txt`.

## `allow-undefined.txt`

Not upstream. `leptos` reaches `wasm-streams`, which declares
`crate-type = ["cdylib", "rlib"]`. Under `-Cinstrument-coverage` cargo links
that cdylib too, and dev-dependencies are not part of a cdylib's link line, so
the object files it emits reference `__llvm_profile_runtime` with nothing
defining it. Passing `--allow-undefined-file` with this one symbol keeps the
dependency cdylib links working while every other unresolved symbol still
fails the link. The coverage job passes it as
`-Clink-args=--allow-undefined-file=$GITHUB_WORKSPACE/vendor/minicov/allow-undefined.txt`.

## When to delete it

As soon as `wasm-bindgen-test` stops pinning `minicov` to exactly 0.3.8:
delete this directory and the `[patch.crates-io]` entry in the workspace
manifest.

[minicov]: https://github.com/Amanieu/minicov