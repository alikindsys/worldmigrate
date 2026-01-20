use uuid::Uuid;

// Modern UUID representation.
// As I don't currently plan to support legacy versions this will do.
#[repr(transparent)]
struct MojUuidRepr([i32; 4]);

impl From<MojUuidRepr> for Uuid {
    fn from(val: MojUuidRepr) -> Self {
        let mut bytes = [0u8; 16];
        for (idx, varint) in val.0.iter().enumerate() {
            bytes[idx * 4..(idx + 1) * 4].copy_from_slice(&varint.to_be_bytes());
        }
        Uuid::from_bytes(bytes)
    }
}

impl From<Uuid> for MojUuidRepr {
    fn from(value: Uuid) -> Self {
        let bytes = value.as_bytes();
        let mut varints = [0i32; 4];
        for i in 0..4 {
            varints[i] = i32::from_be_bytes([
                bytes[i * 4],
                bytes[(i * 4) + 1],
                bytes[(i * 4) + 2],
                bytes[(i * 4) + 3],
            ]);
        }
        MojUuidRepr(varints)
    }
}
