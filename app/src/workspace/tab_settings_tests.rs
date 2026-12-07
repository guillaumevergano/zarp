use settings::Setting;
use warpui::{App, SingletonEntity};

use super::*;
use crate::test_util::settings::initialize_settings_for_tests;
use crate::workspace::header_toolbar_item::HeaderToolbarItemKind;

#[test]
fn use_latest_user_prompt_as_conversation_title_in_tab_names_defaults_to_false() {
    App::test((), |mut app| async move {
        initialize_settings_for_tests(&mut app);

        TabSettings::handle(&app).read(&app, |settings, _ctx| {
            assert!(!*settings.use_latest_user_prompt_as_conversation_title_in_tab_names);
        });
    });
}

#[test]
fn use_latest_user_prompt_as_conversation_title_in_tab_names_uses_vertical_tabs_path() {
    assert_eq!(
        UseLatestUserPromptAsConversationTitleInTabNames::toml_path(),
        Some("appearance.vertical_tabs.use_latest_prompt_as_title")
    );
    assert_eq!(
        UseLatestUserPromptAsConversationTitleInTabNames::hierarchy(),
        Some("appearance.vertical_tabs")
    );
    assert_eq!(
        UseLatestUserPromptAsConversationTitleInTabNames::toml_key(),
        "use_latest_prompt_as_title"
    );
}

#[test]
fn show_vertical_tab_panel_in_restored_windows_defaults_to_false() {
    App::test((), |mut app| async move {
        initialize_settings_for_tests(&mut app);

        TabSettings::handle(&app).read(&app, |settings, _ctx| {
            assert!(!*settings.show_vertical_tab_panel_in_restored_windows);
        });
    });
}

#[test]
fn show_vertical_tab_panel_in_restored_windows_uses_vertical_tabs_path() {
    assert_eq!(
        ShowVerticalTabPanelInRestoredWindows::toml_path(),
        Some("appearance.vertical_tabs.show_panel_in_restored_windows")
    );
    assert_eq!(
        ShowVerticalTabPanelInRestoredWindows::hierarchy(),
        Some("appearance.vertical_tabs")
    );
    assert_eq!(
        ShowVerticalTabPanelInRestoredWindows::toml_key(),
        "show_panel_in_restored_windows"
    );
}

#[test]
fn hide_title_bar_search_bar_in_vertical_tabs_defaults_to_false() {
    App::test((), |mut app| async move {
        initialize_settings_for_tests(&mut app);

        TabSettings::handle(&app).read(&app, |settings, _ctx| {
            assert!(!*settings.hide_title_bar_search_bar_in_vertical_tabs);
        });
    });
}

#[test]
fn hide_title_bar_search_bar_in_vertical_tabs_uses_vertical_tabs_path() {
    assert_eq!(
        HideTitleBarSearchBarInVerticalTabs::toml_path(),
        Some("appearance.vertical_tabs.hide_title_bar_search_bar")
    );
    assert_eq!(
        HideTitleBarSearchBarInVerticalTabs::hierarchy(),
        Some("appearance.vertical_tabs")
    );
    assert_eq!(
        HideTitleBarSearchBarInVerticalTabs::toml_key(),
        "hide_title_bar_search_bar"
    );
}

#[test]
fn header_toolbar_chip_selection_default_contains_code_review() {
    let config = HeaderToolbarChipSelection::Default;
    assert!(config.contains_item(&HeaderToolbarItemKind::CodeReview));
}

#[test]
fn header_toolbar_chip_selection_custom_without_code_review_reports_absent() {
    let config = HeaderToolbarChipSelection::Custom {
        left: vec![
            HeaderToolbarItemKind::TabsPanel,
            HeaderToolbarItemKind::ToolsPanel,
        ],
        right: vec![HeaderToolbarItemKind::NotificationsMailbox],
    };
    assert!(!config.contains_item(&HeaderToolbarItemKind::CodeReview));
    assert!(config.contains_item(&HeaderToolbarItemKind::TabsPanel));
    assert!(config.contains_item(&HeaderToolbarItemKind::ToolsPanel));
    assert!(config.contains_item(&HeaderToolbarItemKind::NotificationsMailbox));
    assert!(!config.contains_item(&HeaderToolbarItemKind::AgentManagement));
}

#[test]
fn header_toolbar_chip_selection_custom_with_code_review_on_left_reports_present() {
    let config = HeaderToolbarChipSelection::Custom {
        left: vec![HeaderToolbarItemKind::CodeReview],
        right: vec![],
    };
    assert!(config.contains_item(&HeaderToolbarItemKind::CodeReview));
}

#[test]
fn header_toolbar_chip_selection_custom_empty_reports_all_absent() {
    let config = HeaderToolbarChipSelection::Custom {
        left: vec![],
        right: vec![],
    };
    for item in HeaderToolbarItemKind::all_items() {
        assert!(!config.contains_item(&item));
    }
}

// Public builds show the full tab menu unless the user opts into the slim one.
#[test]
fn vertical_tabs_full_tab_menu_defaults_to_true() {
    App::test((), |mut app| async move {
        initialize_settings_for_tests(&mut app);

        TabSettings::handle(&app).read(&app, |settings, _ctx| {
            assert!(*settings.vertical_tabs_full_tab_menu);
        });
    });
}

#[test]
fn vertical_tabs_full_tab_menu_uses_vertical_tabs_path() {
    assert_eq!(
        VerticalTabsFullTabMenu::toml_path(),
        Some("appearance.vertical_tabs.full_tab_menu")
    );
    assert_eq!(
        VerticalTabsFullTabMenu::hierarchy(),
        Some("appearance.vertical_tabs")
    );
    assert_eq!(VerticalTabsFullTabMenu::toml_key(), "full_tab_menu");
}

// ---- Zarp: favorites (projects and folders of projects) ----------------------------------------

fn favourite_entry(name: &str, path: &str) -> ProjectEntry {
    ProjectEntry {
        name: name.to_owned(),
        path: path.to_owned(),
        emoji: None,
        dev_command: None,
        dev_url: None,
    }
}

fn favourite_folder(name: &str, projects: &[(&str, &str)]) -> FavouriteProject {
    let mut folder = FavouriteProject::new_folder(name.to_owned());
    folder.projects = projects
        .iter()
        .map(|(name, path)| favourite_entry(name, path))
        .collect();
    folder
}

fn favourite_project(name: &str, path: &str) -> FavouriteProject {
    FavouriteProject::from_entry(favourite_entry(name, path))
}

fn favourite_names(items: &[FavouriteProject]) -> Vec<String> {
    items
        .iter()
        .map(|item| {
            if item.is_folder() {
                let inside: Vec<_> = item.projects.iter().map(|p| p.name.as_str()).collect();
                format!("{}[{}]", item.name, inside.join(","))
            } else {
                item.name.clone()
            }
        })
        .collect()
}

#[test]
fn favourites_turn_a_project_with_apps_into_a_folder() {
    let mut games = favourite_project("Games", "/games");
    games.emoji = Some("🕹️".to_owned());
    games.collapsed = true;
    games.apps = vec![favourite_entry("Poot", "/games/poot")];
    let mut site = favourite_project("Site", "/site");
    // An app in the project's own folder: the project is not listed twice.
    site.apps = vec![favourite_entry("Front", "/site")];
    let items = FavouriteProjects(vec![games, site, favourite_project("Zarp", "/zarp")]).items();

    assert_eq!(
        favourite_names(&items),
        ["Games[Games,Poot]", "Site[Front]", "Zarp"]
    );
    assert!(items[0].is_folder() && items[0].collapsed);
    assert_eq!(items[0].emoji.as_deref(), Some("🕹️"));
    assert!(items[0].path.is_empty() && items[0].apps.is_empty());
    assert!(!items[2].is_folder());
}

#[test]
fn favourites_list_every_project_in_sidebar_order() {
    let favourites = FavouriteProjects(vec![
        favourite_project("A", "/a"),
        favourite_folder("F", &[("B", "/b"), ("C", "/c")]),
        favourite_folder("Empty", &[]),
        favourite_project("D", "/d"),
    ]);
    let paths: Vec<_> = favourites
        .all_projects()
        .into_iter()
        .map(|project| project.path)
        .collect();
    assert_eq!(paths, ["/a", "/b", "/c", "/d"]);
}

#[test]
fn favourites_read_back_what_they_write() {
    use settings_value::SettingsValue as _;
    let favourites = FavouriteProjects(vec![
        favourite_project("A", "/a"),
        favourite_folder("F", &[("B", "/b")]),
        favourite_folder("Empty", &[]),
    ]);
    let read = FavouriteProjects::from_file_value(&favourites.to_file_value());
    assert_eq!(read, Some(favourites));
}

#[test]
fn moving_a_favourite_into_and_out_of_folders() {
    let mut items = vec![
        favourite_project("A", "/a"),
        favourite_folder("F", &[("B", "/b")]),
        favourite_folder("G", &[]),
    ];
    // A top-level project into a folder after it: the folder's index shifts as A leaves.
    assert!(move_favourite_project(
        &mut items,
        ProjectRef::top(0),
        Some(2)
    ));
    assert_eq!(favourite_names(&items), ["F[B]", "G[A]"]);
    // From one folder to another.
    assert!(move_favourite_project(
        &mut items,
        ProjectRef::in_folder(0, 0),
        Some(1)
    ));
    assert_eq!(favourite_names(&items), ["F[]", "G[A,B]"]);
    // Out of its folder: right under it.
    assert!(move_favourite_project(
        &mut items,
        ProjectRef::in_folder(1, 0),
        None
    ));
    assert_eq!(favourite_names(&items), ["F[]", "G[B]", "A"]);
    // Into its own folder, into a project, or a folder into a folder: nothing moves.
    assert!(!move_favourite_project(
        &mut items,
        ProjectRef::in_folder(1, 0),
        Some(1)
    ));
    assert!(!move_favourite_project(
        &mut items,
        ProjectRef::in_folder(1, 0),
        Some(2)
    ));
    assert!(!move_favourite_project(
        &mut items,
        ProjectRef::top(0),
        Some(1)
    ));
    assert!(!move_favourite_project(
        &mut items,
        ProjectRef::top(2),
        None
    ));
    assert_eq!(favourite_names(&items), ["F[]", "G[B]", "A"]);
}

#[test]
fn moving_a_favourite_into_a_folder_that_has_it_does_not_list_it_twice() {
    let mut items = vec![
        favourite_project("B again", "/b"),
        favourite_folder("F", &[("B", "/b")]),
    ];
    items[1].collapsed = true;
    assert!(move_favourite_project(
        &mut items,
        ProjectRef::top(0),
        Some(1)
    ));
    assert_eq!(favourite_names(&items), ["F[B]"]);
    assert!(!items[0].collapsed);
}

#[test]
fn removing_a_folder_keeps_its_projects() {
    let mut items = vec![
        favourite_project("A", "/a"),
        favourite_folder("F", &[("B", "/b"), ("C", "/c")]),
        favourite_project("D", "/d"),
    ];
    assert!(remove_favourite(&mut items, ProjectRef::in_folder(1, 1)));
    assert_eq!(favourite_names(&items), ["A", "F[B]", "D"]);
    assert!(remove_favourite(&mut items, ProjectRef::top(1)));
    assert_eq!(favourite_names(&items), ["A", "B", "D"]);
    assert!(remove_favourite(&mut items, ProjectRef::top(0)));
    assert_eq!(favourite_names(&items), ["B", "D"]);
    assert!(!remove_favourite(&mut items, ProjectRef::top(5)));
}
