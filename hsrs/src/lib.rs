//! Type-safe Rust-to-Haskell FFI with automatic binding generation.
//!
//! Annotate Rust types with `#[hsrs::module]`, `#[hsrs::data_type]`,
//! `#[hsrs::function]`, `#[hsrs::enumeration]`, and `#[hsrs::value_type]`,
//! then run `hsrs-codegen` to produce idiomatic Haskell bindings.
//!
//! See the [repository](https://github.com/harmont-dev/hsrs) for full usage.

#![allow(clippy::missing_docs_in_private_items, clippy::cargo, clippy::expl_impl_clone_on_copy)]

mod borsh_buffer;
mod ffi_utils;

pub use borsh;
pub use borsh_buffer::BorshBuffer;
pub use ffi_utils::borsh_deserialize;
pub use hsrs_macros::{data_type, enumeration, function, module, value_type};
