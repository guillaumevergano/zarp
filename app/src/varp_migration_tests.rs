use std::fs;

use super::migrate_files;

#[test]
fn copies_varps_folders_once_and_leaves_them_in_place() {
    let home = tempfile::tempdir().unwrap();
    let home = home.path();
    let varp = home.join(".varp");
    fs::create_dir_all(varp.join("tab_configs")).unwrap();
    fs::write(varp.join("settings.toml"), "theme = \"night\"\n").unwrap();
    fs::write(varp.join("tab_configs").join("a.toml"), "x").unwrap();
    fs::create_dir_all(varp.join("worktrees").join("repo")).unwrap();
    std::os::unix::fs::symlink("settings.toml", varp.join("link")).unwrap();
    let support = home.join("Library").join("Application Support");
    let state = support.join("com.guillaumevergano.Varp");
    fs::create_dir_all(&state).unwrap();
    fs::write(state.join("warp.sqlite"), "db").unwrap();

    assert!(migrate_files(home).unwrap());

    let zarp = home.join(".zarp");
    assert_eq!(
        fs::read_to_string(zarp.join("settings.toml")).unwrap(),
        "theme = \"night\"\n"
    );
    assert_eq!(
        fs::read_to_string(zarp.join("tab_configs").join("a.toml")).unwrap(),
        "x"
    );
    assert!(!zarp.join("worktrees").exists());
    assert_eq!(
        fs::read_link(zarp.join("link")).unwrap().to_str(),
        Some("settings.toml")
    );
    assert_eq!(
        fs::read_to_string(
            support
                .join("com.guillaumevergano.Zarp")
                .join("warp.sqlite")
        )
        .unwrap(),
        "db"
    );
    // Varp's folders stay as they were.
    assert!(varp.join("worktrees").join("repo").is_dir());
    assert!(state.join("warp.sqlite").exists());
    assert!(!home.join(".zarp.migrating").exists());

    // Once Zarp has its folder, nothing is copied again.
    fs::write(varp.join("settings.toml"), "changed").unwrap();
    assert!(!migrate_files(home).unwrap());
    assert_eq!(
        fs::read_to_string(zarp.join("settings.toml")).unwrap(),
        "theme = \"night\"\n"
    );
}

#[test]
fn nothing_to_copy_without_varp() {
    let home = tempfile::tempdir().unwrap();
    assert!(!migrate_files(home.path()).unwrap());
    assert!(!home.path().join(".zarp").exists());
}
