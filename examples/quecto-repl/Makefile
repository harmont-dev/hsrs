.PHONY: all run build-rust build-haskell codegen clean install-codegen

all: build-rust codegen build-haskell

install-codegen:
	cargo install hsrs-codegen

build-rust:
	cd quecto-vm && cargo build --release

codegen: build-rust install-codegen
	mkdir -p quecto-repl/src
	hsrs-codegen quecto-vm/src/lib.rs -o quecto-repl/src/QuectoVm.hs --module QuectoVm

build-haskell: codegen
	cd quecto-repl && cabal build

run: all
	@cd quecto-repl && cabal run quecto-repl

clean:
	cd quecto-vm && cargo clean
	cd quecto-repl && cabal clean
	rm -f quecto-repl/src/QuectoVm.hs
