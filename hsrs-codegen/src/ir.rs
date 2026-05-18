/// Parsed result from one or more Rust source files.
#[derive(Debug, Clone)]
pub struct ParsedFile {
    pub enums: Vec<FfiEnum>,
    pub modules: Vec<FfiModule>,
    pub value_types: Vec<FfiValueType>,
}

/// A C-compatible enum annotated with `#[hsrs::enumeration]`.
#[derive(Debug, Clone)]
pub struct FfiEnum {
    pub name: String,
    pub variants: Vec<String>,
    pub has_eq: bool,
    pub has_show: bool,
    pub has_ord: bool,
    pub docs: Vec<String>,
}

/// An hsrs module containing a data type and its methods.
#[derive(Debug, Clone)]
pub struct FfiModule {
    pub name: String,
    pub struct_name: String,
    pub functions: Vec<FfiFunction>,
    pub docs: Vec<String>,
}

/// A Borsh-serialized struct annotated with `#[hsrs::value_type]`.
#[derive(Debug, Clone)]
pub struct FfiValueType {
    pub name: String,
    pub fields: Vec<FfiField>,
    pub has_eq: bool,
    pub has_show: bool,
    pub has_ord: bool,
    pub docs: Vec<String>,
}

/// A named field in a value type.
#[derive(Debug, Clone)]
pub struct FfiField {
    pub name: String,
    pub ty: FfiType,
}

/// An FFI-exported function or method.
#[derive(Debug, Clone)]
pub struct FfiFunction {
    pub rust_name: String,
    pub c_name: String,
    pub kind: FfiFunctionKind,
    pub safety: FfiSafety,
    pub params: Vec<FfiParam>,
    pub return_type: Option<FfiType>,
    pub docs: Vec<String>,
    pub borsh_return: bool,
    pub borsh_params: Vec<String>,
}

/// Whether a function is a constructor, method, or destructor.
#[derive(Debug, Clone)]
pub enum FfiFunctionKind {
    Constructor,
    MutMethod,
    RefMethod,
    Destructor,
}

/// FFI safety level for Haskell foreign imports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FfiSafety {
    Safe,
    Unsafe,
    Interruptible,
}

/// A parameter to an FFI function.
#[derive(Debug, Clone)]
pub struct FfiParam {
    pub name: String,
    pub ty: FfiType,
}

/// Rust types that can cross the FFI boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FfiType {
    Int(u8),
    Uint(u8),
    Bool,
    Usize,
    Isize,
    Enum(String),
    Unit,
    ValueType(String),
    Result(Box<Self>, Box<Self>),
    Option(Box<Self>),
    String,
    Vec(Box<Self>),
}
