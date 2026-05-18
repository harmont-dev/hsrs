use safer_ffi::prelude::*;

/// Opaque byte buffer holding borsh-serialized data for FFI transfer.
#[derive_ReprC]
#[repr(opaque)]
pub struct BorshBuffer {
    /// The borsh-serialized bytes.
    bytes: Vec<u8>,
}

impl BorshBuffer {
    /// Serialize a value into a new buffer.
    ///
    /// # Panics
    /// Panics if borsh serialization fails.
    #[allow(clippy::expect_used)]
    pub fn from_borsh<T: borsh::BorshSerialize>(val: &T) -> Self {
        Self::try_from_borsh(val).expect("hsrs: borsh serialization failed")
    }

    /// Try to serialize a value into a new buffer.
    ///
    /// # Errors
    /// Returns an error if borsh serialization fails.
    pub fn try_from_borsh<T: borsh::BorshSerialize>(val: &T) -> Result<Self, borsh::io::Error> {
        borsh::to_vec(val).map(|bytes| Self { bytes })
    }
}

/// Returns the byte length of the serialized data.
#[allow(clippy::missing_docs_in_private_items)]
#[ffi_export]
fn hsrs_borsh_len(buf: &BorshBuffer) -> u64 {
    buf.bytes.len() as u64
}

/// Returns a pointer to the serialized data bytes.
#[allow(clippy::missing_docs_in_private_items)]
#[ffi_export]
fn hsrs_borsh_ptr(buf: &BorshBuffer) -> *const u8 {
    buf.bytes.as_ptr()
}

/// Frees the `BorshBuffer` and its backing memory.
#[allow(clippy::needless_pass_by_value, clippy::missing_docs_in_private_items)]
#[ffi_export]
fn hsrs_borsh_free(buf: repr_c::Box<BorshBuffer>) {
    drop(buf);
}

#[cfg(test)]
#[allow(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::missing_docs_in_private_items,
    clippy::exhaustive_enums,
    clippy::exhaustive_structs,
    clippy::indexing_slicing,
    clippy::shadow_reuse,
    clippy::shadow_same,
    clippy::shadow_unrelated
)]
mod tests {
    use super::*;

    #[test]
    fn from_borsh_serializes_value() {
        let buf = BorshBuffer::from_borsh(&42u32);
        assert!(!buf.bytes.is_empty());
    }

    #[test]
    fn try_from_borsh_returns_ok() {
        let result = BorshBuffer::try_from_borsh(&42u32);
        assert!(result.is_ok());
        assert!(!result.unwrap().bytes.is_empty());
    }

    #[test]
    fn borsh_len_returns_byte_count() {
        let buf = BorshBuffer::from_borsh(&42u32);
        assert_eq!(hsrs_borsh_len(&buf), buf.bytes.len() as u64);
    }

    #[test]
    fn borsh_ptr_returns_valid_pointer() {
        let buf = BorshBuffer::from_borsh(&42u32);
        let ptr = hsrs_borsh_ptr(&buf);
        assert_eq!(ptr, buf.bytes.as_ptr());
    }
}
