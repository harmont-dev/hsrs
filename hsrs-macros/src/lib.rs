#![allow(
    clippy::needless_pass_by_value,
    clippy::missing_panics_doc,
    clippy::module_name_repetitions,
    clippy::missing_docs_in_private_items,
    clippy::exhaustive_enums,
    clippy::exhaustive_structs,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::shadow_reuse,
    clippy::shadow_same,
    clippy::shadow_unrelated,
    clippy::wildcard_imports,
    clippy::cargo,
    clippy::redundant_pub_crate,
    clippy::unnecessary_wraps,
    clippy::expect_used,
    clippy::str_to_string,
    clippy::implicit_clone
)]

mod enumeration;
mod module;
mod value_type;

/// Marks a unit-variant enum for C-compatible FFI as `repr(u8)`.
///
/// Derives `Copy`, `Clone`, `BorshSerialize`, and `BorshDeserialize`.
/// Only unit variants (no fields) are allowed.
///
/// # Example
///
/// ```rust,ignore
/// #[hsrs::enumeration]
/// pub enum Color { Red, Green, Blue }
/// ```
///
/// Expands to:
///
/// ```rust,ignore
/// #[derive_ReprC]
/// #[repr(u8)]
/// #[derive(Clone, Copy, BorshSerialize, BorshDeserialize)]
/// pub enum Color { Red, Green, Blue }
/// ```
///
/// In the generated Haskell, becomes a `Word8` newtype with pattern
/// synonyms for each variant.
#[proc_macro_attribute]
pub fn enumeration(
    _attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    enumeration::expand(item.into()).unwrap_or_else(|err| err.to_compile_error()).into()
}

/// Groups a data type with its methods and generates FFI wrappers.
///
/// The module must contain exactly one [`data_type`] struct and an `impl`
/// block with [`function`]-annotated methods. Enumerations and value types
/// can be defined inside the module and are auto-discovered — no manual
/// listing needed. Generates `#[ffi_export]` wrappers and a destructor.
///
/// Public enumerations and value types defined inside the module are
/// automatically re-exported at the parent scope.
///
/// # Attributes
///
/// - `safety = unsafe` -- forwarded to the code generator for Haskell-side safety annotations.
/// - `value_types(A, B)` -- (optional) declare external types that cross the boundary via Borsh.
///   Only needed for value types defined *outside* the module.
///
/// # Example
///
/// ```rust,ignore
/// #[hsrs::module]
/// mod canvas {
///     #[hsrs::enumeration]
///     pub enum Tool { Brush, Eraser }
///
///     #[hsrs::value_type]
///     pub struct Point { pub x: i32, pub y: i32 }
///
///     #[hsrs::data_type]
///     pub struct Canvas { points: Vec<Point> }
///
///     impl Canvas {
///         #[hsrs::function]
///         pub fn new() -> Self { Self { points: vec![] } }
///
///         #[hsrs::function]
///         pub fn add_point(&mut self, p: Point) {
///             self.points.push(p);
///         }
///
///         #[hsrs::function]
///         pub fn active_tool(&self) -> Tool { Tool::Brush }
///     }
/// }
///
/// // Auto re-exported — use without module prefix:
/// let _ = Tool::Brush;
/// let _ = Point { x: 0, y: 0 };
/// ```
///
/// Generates wrappers named `canvas_new`, `canvas_add_point`,
/// `canvas_active_tool`, and a `canvas_free` destructor. Value types
/// like `Point` are serialized with Borsh; primitives and enumerations
/// pass directly through C FFI.
#[proc_macro_attribute]
pub fn module(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    module::expand(attr.into(), item.into()).unwrap_or_else(|err| err.to_compile_error()).into()
}

/// Marks a struct for by-value FFI transfer via Borsh serialization.
///
/// Derives `Copy`, `Clone`, `BorshSerialize`, and `BorshDeserialize`.
/// All fields must be Borsh-serializable.
///
/// # Example
///
/// ```rust,ignore
/// #[hsrs::value_type]
/// pub struct Point {
///     pub x: i32,
///     pub y: i32,
/// }
/// ```
///
/// Expands to:
///
/// ```rust,ignore
/// #[derive(Copy, Clone, BorshSerialize, BorshDeserialize)]
/// pub struct Point {
///     pub x: i32,
///     pub y: i32,
/// }
/// ```
///
/// In the generated Haskell, becomes a `data` record with Borsh
/// deriving for automatic serialization.
#[proc_macro_attribute]
pub fn value_type(
    _attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    value_type::expand(item.into()).unwrap_or_else(|err| err.to_compile_error()).into()
}

/// Marks the opaque struct inside a [`module`].
///
/// Only valid inside an `#[hsrs::module]` block. The struct gets
/// `repr(opaque)` and crosses FFI as a pointer. In the generated
/// Haskell, becomes a `ForeignPtr` newtype with automatic cleanup
/// via the generated destructor.
///
/// Each module must contain exactly one `data_type` struct.
///
/// # Example
///
/// ```rust,ignore
/// #[hsrs::module]
/// mod counter {
///     #[hsrs::data_type]
///     pub struct Counter { n: u64 }
///     // ...
/// }
/// ```
#[proc_macro_attribute]
pub fn data_type(
    _attr: proc_macro::TokenStream,
    _item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    syn::Error::new(
        proc_macro2::Span::call_site(),
        "`#[hsrs::data_type]` must be used inside a `#[hsrs::module]` block",
    )
    .to_compile_error()
    .into()
}

/// Marks a method for FFI export inside a [`module`].
///
/// Only valid on methods in an `impl` block inside an
/// `#[hsrs::module]`. Generates an `#[ffi_export]` wrapper that
/// handles Borsh serialization for complex parameter and return
/// types.
///
/// Methods can take `&self`, `&mut self`, or no receiver (for
/// constructors that return `Self`).
///
/// Accepts an optional FFI safety level: `#[hsrs::function(unsafe)]`
/// or `#[hsrs::function(interruptible)]`. The default is `safe`.
/// This controls the Haskell `foreign import` calling convention.
///
/// `Result` and `Option` return types are detected automatically
/// and serialized via Borsh -- no annotation needed.
///
/// # Example
///
/// ```rust,ignore
/// impl Counter {
///     #[hsrs::function]
///     pub fn new() -> Self { Self { n: 0 } }
///
///     #[hsrs::function]
///     pub fn increment(&mut self) { self.n += 1; }
///
///     #[hsrs::function]
///     pub fn count(&self) -> u64 { self.n }
///
///     #[hsrs::function]
///     pub fn checked_div(&self, d: u64) -> Result<u64, String> {
///         if d == 0 { Err("division by zero".into()) }
///         else { Ok(self.n / d) }
///     }
/// }
/// ```
#[proc_macro_attribute]
pub fn function(
    _attr: proc_macro::TokenStream,
    _item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    syn::Error::new(
        proc_macro2::Span::call_site(),
        "`#[hsrs::function]` must be used inside a `#[hsrs::module]` block",
    )
    .to_compile_error()
    .into()
}
