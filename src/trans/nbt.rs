// NBT instrospection module
// This is the "best effort" algorythm for any given valid Named Binary Tag.

use std::{
    fs,
    io::{Cursor, Read, Write},
    path::PathBuf,
};

use anyhow::{Context, Result};
use flate2::{Compression, bufread::GzDecoder, write::GzEncoder};
use simdnbt::owned::{BaseNbt, Nbt, NbtCompound, NbtTag};
use uuid::Uuid;

use crate::trans::{MigrateOpts, MojUuidRepr};

pub fn mem_nbt(data: &[u8]) -> Result<Nbt> {
    let mut inner = data;
    let mut input = Vec::new();
    let mut decoder = GzDecoder::new(&mut inner);

    if decoder.read_to_end(&mut input).is_err() {
        input = data.to_vec();
    }

    let mut istream = Cursor::new(&input[..]);
    let nbt = simdnbt::owned::read(&mut istream).with_context(|| "Invalid NBT data.")?;

    Ok(nbt)
}

pub fn file_nbt(opts: MigrateOpts, old_path: PathBuf, new_path: PathBuf) -> Result<()> {
    let data = fs::read(old_path.clone()).unwrap();

    let old_nbt = mem_nbt(&data[..])?;

    let new_nbt = nbt(opts, old_nbt);
    let mut output = Vec::new();
    new_nbt.write(&mut output);

    let encoder = GzEncoder::new(output, Compression::default());
    let writer = encoder.finish()?;

    fs::write(new_path, writer)?;

    if opts.in_place {
        fs::remove_file(old_path)?;
    }

    Ok(())
}

pub fn nbt(opts: MigrateOpts, nbt: Nbt) -> Nbt {
    if let Nbt::Some(base) = nbt {
        let name = base.name().to_str().to_string();
        let mut compound = base.as_compound();
        deep_nbt(opts, &mut compound, "".to_string());
        return Nbt::Some(BaseNbt::new(name, compound));
    }

    Nbt::None
}

fn shallow_nbt(opts: MigrateOpts, value: &mut [i32]) -> Option<Vec<i32>> {
    if value.len() == 4 {
        let existing: Uuid = MojUuidRepr(value.try_into().unwrap()).into();
        let new: MojUuidRepr = opts.new.into();

        if existing == opts.old {
            return Some(new.0.into());
        } else {
            return None;
        }
    }
    None
}

fn deep_nbt(opts: MigrateOpts, value: &mut NbtCompound, nbt_path: String) {
    for (k, v) in value.iter_mut() {
        match v {
            // Recursive case.
            simdnbt::owned::NbtTag::Compound(c) => {
                deep_nbt(opts, c, format!("{}.{:?}", nbt_path, k));
            }
            // Possible UUIDs.
            simdnbt::owned::NbtTag::IntArray(xs) => {
                // If we can perform a swap then we do.
                if let Some(swap) = shallow_nbt(opts, xs) {
                    println!("Swapped {}.{:?}", nbt_path, k);
                    *v = NbtTag::IntArray(swap)
                };
            }
            // We literally couldn't be bothered.
            _ => {}
        }
    }
}
