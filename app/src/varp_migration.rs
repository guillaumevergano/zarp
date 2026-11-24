//! Zarp: on the first launch after the rename, copies what Varp (Zarp's name before) left on
//! disk, so settings, favourite projects, history and preferences carry over. It copies and never
//! moves: Varp keeps working, and its folders stay as a backup.
//!
//! - `~/.varp` → `~/.zarp` (settings, tab configs, Claude Code status line files), except
//!   `worktrees`: a git worktree records its absolute path, so a copy would be broken. Worktrees
//!   made by Varp stay where they are and keep working.
//! - `~/Library/Application Support/com.guillaumevergano.Varp` → `….Zarp` (the database).
//! - The `com.guillaumevergano.Varp` user defaults → `com.guillaumevergano.Zarp`, through
//!   `defaults`, so `cfprefsd` sees them.
//!
//! It runs only when `~/.zarp` does not exist yet, so it happens once. `~/.zarp` is written under
//! a temporary name and renamed at the end: an interrupted copy is started over next time.

use std::io;
use std::path::Path;

use warp_core::channel::{Channel, ChannelState};

const OLD_APP_ID: &str = "com.guillaumevergano.Varp";
const NEW_APP_ID: &str = "com.guillaumevergano.Zarp";
const OLD_DIR: &str = ".varp";
const NEW_DIR: &str = ".zarp";
/// Entries of `~/.varp` that are not copied.
const SKIPPED: &[&str] = &["worktrees"];

/// Copies Varp's data for Zarp if this is Zarp's first launch. Call before anything reads Zarp's
/// settings.
pub fn run() {
    if ChannelState::channel() != Channel::Oss || ChannelState::data_profile().is_some() {
        return;
    }
    let Some(home) = dirs::home_dir() else {
        return;
    };
    match migrate_files(&home) {
        Ok(true) => copy_preferences(),
        Ok(false) => {}
        Err(error) => log::warn!("Could not copy Varp's data for Zarp: {error}"),
    }
}

/// Copies Varp's folders under `home`. `Ok(false)` when there is nothing to do: Zarp already has
/// its folder, or Varp left none.
pub(crate) fn migrate_files(home: &Path) -> io::Result<bool> {
    let old = home.join(OLD_DIR);
    let new = home.join(NEW_DIR);
    if new.exists() || !old.is_dir() {
        return Ok(false);
    }
    let support = home.join("Library").join("Application Support");
    let old_state = support.join(OLD_APP_ID);
    let new_state = support.join(NEW_APP_ID);
    if old_state.is_dir() && !new_state.exists() {
        let partial = support.join(format!("{NEW_APP_ID}.migrating"));
        remove_if_present(&partial)?;
        copy_dir(&old_state, &partial, &[])?;
        std::fs::rename(&partial, &new_state)?;
    }
    let partial = home.join(format!("{NEW_DIR}.migrating"));
    remove_if_present(&partial)?;
    copy_dir(&old, &partial, SKIPPED)?;
    std::fs::rename(&partial, &new)?;
    Ok(true)
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match std::fs::remove_dir_all(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Copies `from` into the new folder `to`, keeping symbolic links as links and file permissions.
fn copy_dir(from: &Path, to: &Path, skipped: &[&str]) -> io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if skipped.iter().any(|skip| name == *skip) {
            continue;
        }
        let source = entry.path();
        let target = to.join(&name);
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            std::os::unix::fs::symlink(std::fs::read_link(&source)?, &target)?;
        } else if kind.is_dir() {
            copy_dir(&source, &target, &[])?;
        } else {
            std::fs::copy(&source, &target)?;
        }
    }
    Ok(())
}

/// Copies Varp's user defaults to Zarp's domain, unless Zarp already has some.
fn copy_preferences() {
    let Some(home) = dirs::home_dir() else {
        return;
    };
    let preferences = home.join("Library").join("Preferences");
    if !preferences.join(format!("{OLD_APP_ID}.plist")).exists()
        || preferences.join(format!("{NEW_APP_ID}.plist")).exists()
    {
        return;
    }
    let file = std::env::temp_dir().join(format!("zarp-preferences-{}.plist", std::process::id()));
    let defaults = |args: &[&std::ffi::OsStr]| {
        command::blocking::Command::new("/usr/bin/defaults")
            .args(args)
            .status()
            .is_ok_and(|status| status.success())
    };
    let copied = defaults(&["export".as_ref(), OLD_APP_ID.as_ref(), file.as_os_str()])
        && defaults(&["import".as_ref(), NEW_APP_ID.as_ref(), file.as_os_str()]);
    if !copied {
        log::warn!("Could not copy Varp's preferences for Zarp");
    }
    let _ = std::fs::remove_file(&file);
}

#[cfg(test)]
#[path = "varp_migration_tests.rs"]
mod tests;
