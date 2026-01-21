use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use uuid::Uuid;
use uuid_mc::PlayerUuid;

use crate::trans::{
    MigrateOpts,
    player::{advancements, player_data, statistics},
};

pub mod trans;

/// An utility for migrating a minecraft's player data across uuids.
#[derive(Parser, Debug)]
struct Args {
    /// Specify the input UUID directly.
    #[arg(short, long)]
    input: Option<Uuid>,
    /// Specify the output UUID directly.
    #[arg(short, long)]
    output: Option<Uuid>,
    /// Resolve input UUID from a Mojang account username.
    #[arg(long)]
    from_mojang: Option<String>,
    /// Resolve input UUID from an offline account username.
    #[arg(long)]
    from_offline: Option<String>,
    /// Resolve output UUID to a Mojang account username.
    #[arg(long)]
    to_mojang: Option<String>,
    /// Resolve output UUID to an offline account username.
    #[arg(long)]
    to_offline: Option<String>,
    /// Modify files directly in place
    #[arg(long, default_value_t = false)]
    in_place: bool,
    /// Overwrite existing UUIDs with new data instead of skipping.
    #[arg(long, default_value_t = false)]
    overwrite: bool,
    /// Reverse the mapping from the file (only useful with --in-place).
    #[arg(short, long, default_value_t = false)]
    reverse: bool,
    /// Provide a JSON file with UUID mappings.
    #[arg(short, long)]
    file: Option<PathBuf>,
    /// Path to the world folder.
    #[arg()]
    level_path: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let mut input_uuid = args.input;
    let mut output_uuid = args.output;

    // Resolve optional names.
    if let Some(offline) = args.from_offline {
        let player = PlayerUuid::new_with_offline_username(&offline);
        let id = player.as_uuid();
        input_uuid = Some(*id);
        println!("[Resolved Input UUID] (OfflinePlayer:{offline}) -> `{id}`");
    }

    if let Some(offline) = args.to_offline {
        let player = PlayerUuid::new_with_offline_username(&offline);
        let id = player.as_uuid();
        output_uuid = Some(*id);
        println!("[Resolved Output UUID] (OfflinePlayer:{offline}) -> `{id}`");
    }

    if let Some(online) = args.from_mojang {
        let player = PlayerUuid::new_with_online_username(&online)
            .with_context(|| format!("Username {} was not found on mojang's database.", online))?;
        let id = player.as_uuid();
        input_uuid = Some(*id);
        println!("[Resolved Input UUID] {online} -> `{id}`");
    }

    if let Some(online) = args.to_mojang {
        let player = PlayerUuid::new_with_online_username(&online)
            .with_context(|| format!("Username {} was not found on mojang's database.", online))?;
        let id = player.as_uuid();
        output_uuid = Some(*id);
        println!("[Resolved Output UUID] {online} -> `{id}`");
    }

    let input = input_uuid
        .with_context(|| "No valid input options were set. Did you forget to add `-i`, `--input`, `--from-offline` or `--from-mojang`?")?;

    let output = output_uuid
        .with_context(|| "No valid output options were set.  Did you forget to add `-o`, `--output`, `--to-offline` or `--to-mojang`?")?;

    let opts = MigrateOpts {
        old: input,
        new: output,
        overwrite: args.overwrite,
        in_place: args.in_place,
    };

    let pd_folder = args.level_path.join("playerdata");
    let adv_folder = args.level_path.join("advancements");
    let stat_folder = args.level_path.join("stats");

    player_data(opts, pd_folder)?;
    advancements(opts, adv_folder)?;
    statistics(opts, stat_folder)?;

    Ok(())
}
