# QuectoVM REPL

A Haskell REPL backed by a Rust computation engine, demonstrating
[hsrs](https://github.com/harmont-dev/hsrs) — type-safe Rust → Haskell FFI.

## What this shows

| hsrs feature | Rust | Haskell |
|---|---|---|
| Enumeration | `Register` (`Reg0`, `Reg1`) | `Word8` newtype + pattern synonyms |
| Value type | `VmError { code: u32 }` | `data VmError` with Borsh deriving |
| Opaque data type | `QuectoVm` (2-register VM) | `ForeignPtr` with automatic cleanup |
| Result return | `safe_div → Result<i64, VmError>` | `safeDiv → IO (Either VmError Int64)` |
| Option return | `nonzero → Option<i64>` | `nonzero → IO (Maybe Int64)` |
| Safety annotations | `#[hsrs::function(safe)]` | `foreign import ccall safe` |

## Prerequisites

- **Rust:** [rustup.rs](https://rustup.rs)
- **Haskell:** GHC + cabal via [ghcup](https://www.haskell.org/ghcup/)

## Run it

```sh
make run
```

Example session:

```
QuectoVM REPL — a Haskell frontend for a Rust computation engine
Powered by hsrs  ·  type :help for commands, :quit to exit

quecto> 6 * 7
42
quecto> 100 / 0
error: division by zero
quecto> 100 - 58
42
quecto> :quit
```

## Project structure

```
quecto-vm/              Rust crate (the computation engine)
  src/lib.rs            QuectoVM with hsrs annotations
quecto-repl/            Haskell project (the REPL frontend)
  src/QuectoVm.hs      Generated bindings (checked in)
  app/Main.hs           REPL using haskeline
Makefile                Builds Rust → Haskell → runs
```

## Regenerating bindings

If you modify `quecto-vm/src/lib.rs`, regenerate the Haskell module:

```sh
cargo install hsrs-codegen
make codegen
```

## Linking troubleshooting

The Haskell executable links against the Rust static library. If you hit
linker errors, you may need to adjust system library flags in
`quecto-repl/quecto-repl.cabal` under the platform-specific sections.

Run this in `quecto-vm/` to see what your Rust toolchain needs:

```sh
cargo rustc --release -- --print native-static-libs
```
