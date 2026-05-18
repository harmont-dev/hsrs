.PHONY: all run build-rust build-haskell codegen clean

all: build-rust build-haskell

build-rust:
	cd quecto-vm && cargo build --release

build-haskell: build-rust
	cd quecto-repl && cabal build

run: all
	@cd quecto-repl && cabal run quecto-repl

# Regenerate Haskell bindings (requires: cargo install hsrs-codegen)
codegen:
	hsrs-codegen quecto-vm/src/lib.rs -o quecto-repl/src/QuectoVm.hs --module QuectoVm

clean:
	cd quecto-vm && cargo clean
	cd quecto-repl && cabal clean
