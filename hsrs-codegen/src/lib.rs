//! Haskell code generator for hsrs FFI bindings.
//!
//! Parses Rust source files for hsrs annotations and generates
//! Haskell modules with foreign imports and type-safe wrappers.

#![allow(
    clippy::missing_docs_in_private_items,
    clippy::exhaustive_enums,
    clippy::exhaustive_structs,
    clippy::cargo
)]

pub mod haskell;
pub mod ir;
pub mod parser;
