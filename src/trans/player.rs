// Migration of player data

use std::{fs, path::PathBuf, time::Duration};

use anyhow::Result;
use indicatif::ProgressBar;

use crate::trans::{MigrateOpts, MigrationErr, nbt::file_nbt};

/// Migration of Player Data for any given uuid based on migrate opts.
/// Here "player data" means:
/// - The information contained inside of the `playerdata` folder inside the minecraft world.
///
/// This function expects the [folder] parameter to be the resolved path to `playerdata`.
///
/// Vanilla format
/// ---
/// `playerdata`/`<UUID>`.{dat, dat_old}
/// Note: Files contained within are NBT files.
pub fn player_data(opts: MigrateOpts, folder: PathBuf) -> Result<()> {
    let bar = ProgressBar::new_spinner();
    bar.set_message(format!(
        "Migrating `playerdata` for {:.8}-... -> {:.8}-...",
        opts.old, opts.new
    ));
    bar.enable_steady_tick(Duration::from_millis(100));

    let old_dat = folder.join(format!("{}.dat", opts.old));
    let old_dat_old = folder.join(format!("{}.dat_old", opts.old));

    let new_dat = folder.join(format!("{}.dat", opts.new));
    let new_dat_old = folder.join(format!("{}.dat_old", opts.new));

    let mut new_path = folder.clone();
    new_path.push(opts.new.to_string());

    if !old_dat.exists() && !old_dat_old.exists() {
        bar.finish_with_message(format!("`playerdata` for {:<8}-... was not found.", opts.old));
        return Err(MigrationErr::OldUuidNotFound.into());
    }

    if (new_dat.exists() || new_dat_old.exists()) && !opts.overwrite {
        bar.finish_with_message(format!(
            "`playerdata` for {:<8}-... was found but overwriting it was not allowed.",
            opts.new
        ));
        return Err(MigrationErr::NoOverwrite.into());
    }

    file_nbt(opts, old_dat_old, new_dat_old)?;
    file_nbt(opts, old_dat, new_dat)?;

    bar.finish_with_message(format!(
        "Migrated `playerdata` for {:<8}-... -> {:<8}-...",
        opts.old, opts.new
    ));

    Ok(())
}

/// Migrate advancements for for any given uuid based on migrate opts.
/// Here "advancements" means:
/// - The information contained inside of the `advancements` folder inside the minecraft world.
///
/// This function expects the [folder] parameter to be the resolved path to `advancements`.
///
/// Vanilla format
/// ---
/// `advancements`/`<UUID>`.json
/// Note: Simply renaming the file or cloning it is enough to migrate the data.
pub fn advancements(opts: MigrateOpts, folder: PathBuf) -> Result<()> {
    let bar = ProgressBar::new_spinner();
    bar.set_message(format!(
        "Migrating `advancements` for {:<8}-... -> {:<8}-...",
        opts.old, opts.new
    ));
    bar.enable_steady_tick(Duration::from_millis(100));

    let old_file = folder.join(format!("{}.json", opts.old));
    let new_file = folder.join(format!("{}.json", opts.new));

    if !old_file.exists() {
        bar.finish_with_message(format!("`advancements` for {:.8}-... was not found.", opts.old));
        return Err(MigrationErr::OldUuidNotFound.into());
    }

    if new_file.exists() && !opts.overwrite {
        bar.finish_with_message(format!(
            "`advancements` for {:<8}-... was found but overwriting it was not allowed.",
            opts.new
        ));
        return Err(MigrationErr::NoOverwrite.into());
    }

    if opts.in_place {
        fs::rename(old_file, new_file)?;
    } else {
        fs::copy(old_file, new_file)?;
    }

    bar.finish_with_message(format!(
        "Migrated `advancements` for {:<8}-... -> {:<8}-...",
        opts.old, opts.new
    ));

    Ok(())
}

/// Migrate statistics for for any given uuid based on migrate opts.
/// Here "statistics" means:
/// - The information contained inside of the `stats` folder inside the minecraft world.
///
/// This function expects the [folder] parameter to be the resolved path to `stats`.
///
/// Vanilla format
/// ---
/// `stats`/`<UUID>`.json
/// Note: Simply renaming the file or cloning it is enough to migrate the data.
pub fn statistics(opts: MigrateOpts, folder: PathBuf) -> Result<()> {
    let bar = ProgressBar::new_spinner();
    bar.set_message(format!(
        "Migrating `statistics` for {:<8}-... -> {:<8}-...",
        opts.old, opts.new
    ));
    bar.enable_steady_tick(Duration::from_millis(100));

    let old_file = folder.join(format!("{}.json", opts.old));
    let new_file = folder.join(format!("{}.json", opts.new));

    if !old_file.exists() {
        bar.finish_with_message(format!("`advancements` for {:.8}-... was not found.", opts.old));
        return Err(MigrationErr::OldUuidNotFound.into());
    }

    if new_file.exists() && !opts.overwrite {
        bar.finish_with_message(format!(
            "`statistics` for {:<8}-... was found but overwriting it was not allowed.",
            opts.new
        ));
        return Err(MigrationErr::NoOverwrite.into());
    }

    if opts.in_place {
        fs::rename(old_file, new_file)?;
    } else {
        fs::copy(old_file, new_file)?;
    }

    bar.finish_with_message(format!(
        "Migrated `statistics` for {:<8}-... -> {:<8}-...",
        opts.old, opts.new
    ));

    Ok(())
}
