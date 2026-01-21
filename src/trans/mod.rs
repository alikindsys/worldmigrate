use thiserror::Error;
use uuid::Uuid;

pub mod level;
pub mod nbt;
pub mod player;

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

#[derive(Clone, Copy)]
pub struct MigrateOpts {
    pub old: Uuid,
    pub new: Uuid,
    pub overwrite: bool,
    pub in_place: bool,
}

#[derive(Error, Debug)]
pub enum MigrationErr {
    /// When the new uuid exits and it was skipped since overwrite was not set.
    #[error("Not overwriting existing files. Skipping.")]
    NoOverwrite,
    /// When the old uuid doesn't exist.
    #[error("Source UUID was not found.")]
    OldUuidNotFound,
}
