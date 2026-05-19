//! Type-safe Rust-to-Haskell FFI with automatic binding generation.
//!
//! Annotate Rust types and functions, run
//! [`hsrs-codegen`](https://crates.io/crates/hsrs-codegen), and get
//! idiomatic Haskell with automatic memory management and Borsh
//! serialization.
//!
//! # Quick start
//!
//! **Rust side** — add `hsrs` to your crate:
//!
//! ```toml
//! [lib]
//! crate-type = ["lib", "staticlib"]
//!
//! [dependencies]
//! hsrs = "0.1"
//! ```
//!
//! **Haskell side** — add the runtime package:
//!
//! ```cabal
//! build-depends:
//!     hsrs >= 0.1 && < 0.2
//! ```
//!
//! **Install the code generator:**
//!
//! ```sh
//! cargo install hsrs-codegen
//! ```
//!
//! ## 1. Annotate your Rust code
//!
//! ```rust,ignore
//! #[hsrs::value_type]
//! pub struct Point {
//!     pub x: i32,
//!     pub y: i32,
//! }
//!
//! #[hsrs::module(value_types(Point))]
//! mod canvas {
//!     #[hsrs::data_type]
//!     pub struct Canvas {
//!         points: Vec<Point>,
//!     }
//!
//!     impl Canvas {
//!         #[hsrs::function]
//!         pub fn new() -> Self {
//!             Self { points: vec![] }
//!         }
//!
//!         #[hsrs::function]
//!         pub fn add_point(&mut self, p: Point) {
//!             self.points.push(p);
//!         }
//!
//!         #[hsrs::function]
//!         pub fn count(&self) -> u64 {
//!             self.points.len() as u64
//!         }
//!     }
//! }
//! ```
//!
//! ## 2. Generate Haskell bindings
//!
//! ```sh
//! hsrs-codegen src/lib.rs -o Bindings.hs
//! ```
//!
//! ## 3. Use from Haskell
//!
//! ```haskell
//! import Bindings
//!
//! main :: IO ()
//! main = do
//!   c <- new
//!   addPoint c (Point 10 20)
//!   n <- count c
//!   print n  -- 1
//! ```
//!
//! Memory is managed automatically via `ForeignPtr`, and complex types
//! like `Point` are serialized across the boundary with Borsh.
//!
//! # Annotations
//!
//! | Attribute | Purpose | Haskell result |
//! |-----------|---------|----------------|
//! | [`module`] | Group a data type with its methods | FFI wrappers + destructor |
//! | [`data_type`] | Opaque struct passed by pointer | `ForeignPtr` newtype |
//! | [`function`] | Export a method over FFI | Type-safe wrapper function |
//! | [`enumeration`] | C-compatible unit-variant enum | `Word8` newtype + patterns |
//! | [`value_type`] | Struct transferred by value via Borsh | `data` record |
//!
//! # Type mapping
//!
//! | Rust | Haskell | Transfer |
//! |------|---------|----------|
//! | `i8`..`i64` | `Int8`..`Int64` | Direct (C FFI) |
//! | `u8`..`u64` | `Word8`..`Word64` | Direct (C FFI) |
//! | `bool` | `CBool` | Direct (C FFI) |
//! | `usize` / `isize` | `Word64` / `Int64` | Direct (C FFI) |
//! | `String` | `Text` | Borsh |
//! | `Vec<T>` | `[T]` | Borsh |
//! | `Option<T>` | `Maybe T` | Borsh |
//! | `Result<T, E>` | `Either E T` | Borsh |
//! | `#[enumeration]` enum | `Word8` newtype | Direct (C FFI) |
//! | `#[value_type]` struct | `data` record | Borsh |

#![allow(clippy::missing_docs_in_private_items, clippy::cargo, clippy::expl_impl_clone_on_copy)]

mod borsh_buffer;
mod ffi_utils;

pub use borsh;
pub use borsh_buffer::BorshBuffer;
pub use ffi_utils::borsh_deserialize;
pub use hsrs_macros::{data_type, enumeration, function, module, value_type};
