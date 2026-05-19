// Edge case exercises for macro expansion.
// If this compiles, all macro paths work.

#![allow(
    dead_code,
    unused_variables,
    clippy::exhaustive_enums,
    clippy::exhaustive_structs,
    clippy::expl_impl_clone_on_copy,
    clippy::many_single_char_names,
    clippy::missing_const_for_fn,
    clippy::must_use_candidate,
    clippy::needless_pass_by_ref_mut,
    clippy::needless_pass_by_value,
    clippy::new_without_default,
    clippy::no_effect_underscore_binding,
    clippy::unnecessary_wraps,
    clippy::unused_self
)]

// --- Enum edge cases ---

#[hsrs::enumeration]
pub enum SingleVariant {
    Only,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
#[hsrs::enumeration]
pub enum ManyVariants {
    V0,
    V1,
    V2,
    V3,
    V4,
    V5,
    V6,
    V7,
}

#[hsrs::enumeration]
pub enum BareEnum {
    A,
    B,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
#[hsrs::value_type]
pub struct DerivedValueType {
    pub x: i32,
}

// --- Module edge cases ---

#[hsrs::module]
mod bare_module {
    #[hsrs::data_type]
    pub struct BareModule {
        val: i32,
    }

    impl BareModule {
        #[hsrs::function]
        pub fn new() -> Self {
            Self { val: 0 }
        }
    }
}

#[hsrs::module]
mod constructor_only {
    #[hsrs::data_type]
    pub struct ConstructorOnly {
        x: i32,
    }

    impl ConstructorOnly {
        #[hsrs::function]
        pub fn new() -> Self {
            Self { x: 0 }
        }
    }
}

#[hsrs::module]
mod all_method_kinds {
    #[hsrs::data_type]
    pub struct AllKinds {
        val: i64,
    }

    impl AllKinds {
        #[hsrs::function]
        pub fn new() -> Self {
            Self { val: 0 }
        }

        #[hsrs::function]
        pub fn get(&self) -> i64 {
            self.val
        }

        #[hsrs::function]
        pub fn set(&mut self, v: i64) {
            self.val = v;
        }

        #[hsrs::function]
        pub fn void_ref(&self) {}

        #[hsrs::function]
        pub fn void_mut(&mut self) {}
    }
}

#[hsrs::module]
mod many_params {
    #[hsrs::data_type]
    pub struct ManyParams {
        val: i32,
    }

    impl ManyParams {
        #[hsrs::function]
        pub fn new() -> Self {
            Self { val: 0 }
        }

        #[hsrs::function]
        pub fn all_ints(&mut self, a: i8, b: i16, c: i32, d: i64) {}

        #[hsrs::function]
        pub fn all_uints(&mut self, a: u8, b: u16, c: u32, d: u64) {}

        #[hsrs::function]
        pub fn bool_and_sizes(&mut self, flag: bool, us: usize, is: isize) {}
    }
}

#[hsrs::module]
mod enum_user {
    #[hsrs::data_type]
    pub struct EnumUser {
        val: i32,
    }

    impl EnumUser {
        #[hsrs::function]
        pub fn new() -> Self {
            Self { val: 0 }
        }

        #[hsrs::function]
        pub fn set_single(&mut self, s: SingleVariant) {
            let _ = s;
        }

        #[hsrs::function]
        pub fn set_many(&mut self, m: ManyVariants) {
            let _ = m;
        }
    }
}

#[hsrs::module]
mod borsh_user {
    #[hsrs::value_type]
    pub struct BorshOneField {
        pub val: i64,
    }

    #[hsrs::value_type]
    pub struct BorshAllPrimitives {
        pub a: i8,
        pub b: i16,
        pub c: i32,
        pub d: i64,
        pub e: u8,
        pub f: u16,
        pub g: u32,
        pub h: u64,
        pub i: bool,
    }

    #[hsrs::data_type]
    pub struct BorshUser {
        val: i32,
    }

    impl BorshUser {
        #[hsrs::function]
        pub fn new() -> Self {
            Self { val: 0 }
        }

        #[hsrs::function]
        pub fn get_field(&self) -> BorshOneField {
            BorshOneField { val: 0 }
        }

        #[hsrs::function]
        pub fn set_field(&mut self, f: BorshOneField) {
            let _ = f;
        }

        #[hsrs::function]
        pub fn roundtrip(&mut self, p: BorshAllPrimitives) -> BorshOneField {
            let _ = p;
            BorshOneField { val: 0 }
        }
    }
}

#[hsrs::module]
mod fallible {
    #[hsrs::value_type]
    pub struct FallibleOneField {
        pub val: i64,
    }

    #[hsrs::data_type]
    pub struct Fallible {
        val: i32,
    }

    impl Fallible {
        #[hsrs::function]
        pub fn new() -> Self {
            Self { val: 0 }
        }

        #[hsrs::function]
        pub fn try_get(&self) -> Result<i64, FallibleOneField> {
            Ok(0)
        }

        #[hsrs::function]
        pub fn maybe_get(&self) -> Option<i64> {
            None
        }
    }
}

#[hsrs::module(safety = unsafe)]
mod fast_module {
    #[hsrs::data_type]
    pub struct FastModule {
        val: i32,
    }

    impl FastModule {
        #[hsrs::function]
        pub fn new() -> Self {
            Self { val: 0 }
        }

        #[hsrs::function]
        pub fn fast_get(&self) -> i32 {
            self.val
        }

        #[hsrs::function(safe)]
        pub fn safe_get(&self) -> i32 {
            self.val
        }

        #[hsrs::function(interruptible)]
        pub fn blocking_get(&self) -> i32 {
            self.val
        }
    }
}

#[hsrs::module(safety = unsafe)]
mod combined_attrs {
    #[hsrs::value_type]
    pub struct CombinedOneField {
        pub val: i64,
    }

    #[hsrs::data_type]
    pub struct Combined {
        val: i32,
    }

    impl Combined {
        #[hsrs::function]
        pub fn new() -> Self {
            Self { val: 0 }
        }

        #[hsrs::function]
        pub fn get(&self) -> CombinedOneField {
            CombinedOneField { val: 0 }
        }

        #[hsrs::function(safe)]
        pub fn slow_get(&self) -> CombinedOneField {
            CombinedOneField { val: 0 }
        }
    }
}

#[hsrs::module]
mod inline_types {
    #[hsrs::enumeration]
    pub enum InlineEnum {
        A,
        B,
    }

    #[hsrs::value_type]
    pub struct InlineValue {
        pub field: i32,
    }

    #[hsrs::data_type]
    pub struct InlineModule {
        val: i32,
    }

    impl InlineModule {
        #[hsrs::function]
        pub fn new() -> Self {
            Self { val: 0 }
        }

        #[hsrs::function]
        pub fn get_value(&self) -> InlineValue {
            InlineValue { field: 0 }
        }

        #[hsrs::function]
        pub fn set_enum(&mut self, e: InlineEnum) {
            let _ = e;
        }

        #[hsrs::function]
        pub fn roundtrip(&mut self, v: InlineValue) -> InlineValue {
            v
        }
    }
}

fn _use_inline_types() {
    let _ = InlineEnum::A;
    let _ = InlineValue { field: 42 };
}

#[test]
fn edge_cases_compile() {
    // Compilation of this file IS the test.
    // Every macro edge case above must expand without errors.
}
