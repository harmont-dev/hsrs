//! Type-safe Rust-to-Haskell FFI with automatic binding generation.
//!
//! Annotate Rust types and functions, run
//! [`hsrs-codegen`](https://crates.io/crates/hsrs-codegen), and get
//! idiomatic Haskell with automatic memory management and Borsh
//! serialization.
//!
//! # Example
//!
//! ```rust,ignore
//! #[derive(Debug, PartialEq)]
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
//! Generate bindings:
//!
//! ```sh
//! cargo run -p hsrs-codegen -- src/lib.rs -o Bindings.hs
//! ```
//!
//! The generated Haskell:
//!
//! ```haskell
//! data CanvasRaw
//! newtype Canvas = Canvas (ForeignPtr CanvasRaw)
//!
//! data Point = Point
//!   { pointX :: Int32
//!   , pointY :: Int32
//!   } deriving (Generic, Eq, Show)
//!
//! new      :: IO Canvas
//! addPoint :: Canvas -> Point -> IO ()
//! count    :: Canvas -> IO Word64
//! ```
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
