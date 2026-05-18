/// Deserialize a borsh value from a raw byte pointer and length.
///
/// # Safety
/// `ptr` must point to `len` readable bytes.
///
/// # Panics
/// Panics if borsh deserialization fails.
#[must_use]
#[allow(unsafe_code, clippy::expect_used, clippy::cast_possible_truncation)]
pub unsafe fn borsh_deserialize<T: borsh::BorshDeserialize>(ptr: *const u8, len: u64) -> T {
    let bytes = unsafe { core::slice::from_raw_parts(ptr, len as usize) };
    borsh::from_slice(bytes).expect("hsrs: borsh deserialization failed")
}

#[cfg(test)]
#[allow(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo,
    clippy::unwrap_used,
    clippy::expect_used,
    unsafe_code,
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
    fn borsh_deserialize_roundtrips() {
        let original: u32 = 42;
        let bytes = borsh::to_vec(&original).unwrap();
        let result: u32 = unsafe { borsh_deserialize(bytes.as_ptr(), bytes.len() as u64) };
        assert_eq!(result, original);
    }
}
