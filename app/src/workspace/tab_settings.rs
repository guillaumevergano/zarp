use crate::workspace::action::ProjectRef;
use std::collections::HashMap;
use std::path::Path;

use settings::macros::define_settings_group;
use settings::{RespectUserSyncSetting, SupportedPlatforms, SyncToCloud};
use warp_core::ui::theme::AnsiColorIdentifier;

#[derive(
    Default,
    Debug,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Copy,
    Clone,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "Where new tabs are placed in the tab bar.",
    rename_all = "snake_case"
)]
pub enum NewTabPlacement {
    #[default]
    AfterCurrentTab,
    AfterAllTabs,
}

settings::macros::implement_setting_for_enum!(
    NewTabPlacement,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Never,
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "general.new_tab_placement",
    description: "Where new tabs are placed in the tab bar.",
);

#[derive(
    Default,
    Debug,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Copy,
    Clone,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "Position of the close button on tabs.",
    rename_all = "snake_case"
)]
pub enum TabCloseButtonPosition {
    #[default]
    Right,
    Left,
}

settings::macros::implement_setting_for_enum!(
    TabCloseButtonPosition,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Globally(RespectUserSyncSetting::Yes),
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "appearance.tabs.tab_close_button_position",
    description: "Position of the close button on tabs.",
);

/// Visibility options for workspace decorations like the tab bar.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "When workspace decorations such as the tab bar are visible.",
    rename_all = "snake_case"
)]
pub enum WorkspaceDecorationVisibility {
    /// Always show workspace decorations.
    AlwaysShow,
    /// Hide workspace decorations if fullscreen.
    #[default]
    HideFullscreen,
    /// Only show workspace decorations on hover.
    OnHover,
}

settings::macros::implement_setting_for_enum!(
    WorkspaceDecorationVisibility,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Globally(RespectUserSyncSetting::Yes),
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "appearance.tabs.workspace_decoration_visibility",
    description: "When workspace decorations such as the tab bar are visible.",
);

impl WorkspaceDecorationVisibility {
    /// Choose a visibility setting that's logically opposite from this one.
    pub fn toggled(self) -> Self {
        // If we add other variants, there should still be logical opposites for each. For example,
        // toggling from any form of hidden workspace decorations should re-enable them.
        match self {
            WorkspaceDecorationVisibility::AlwaysShow => WorkspaceDecorationVisibility::OnHover,
            WorkspaceDecorationVisibility::OnHover => WorkspaceDecorationVisibility::HideFullscreen,
            WorkspaceDecorationVisibility::HideFullscreen => WorkspaceDecorationVisibility::OnHover,
        }
    }

    /// True if this is a setting where workspace decorations are hidden by default.
    pub fn hides_decorations_by_default(self) -> bool {
        matches!(self, WorkspaceDecorationVisibility::OnHover,)
    }

    /// True if *window* decorations should be shown.
    pub fn show_window_decorations(self) -> bool {
        !matches!(self, WorkspaceDecorationVisibility::OnHover)
    }
}

/// Represents the color state for a directory entry in the tab-color settings.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "Color assignment state for a directory's tab.",
    rename_all = "snake_case"
)]
pub enum DirectoryTabColor {
    /// User explicitly removed this directory. Retained for backwards compatibility with settings files written by older versions.
    #[schemars(description = "The directory was explicitly removed from tab coloring.")]
    Suppressed,
    /// Directory is tracked but has no assigned color.
    #[schemars(description = "The directory is tracked but has no assigned color.")]
    Unassigned,
    /// Directory is tracked with a specific color.
    #[schemars(description = "The directory is assigned a specific color.")]
    Color(AnsiColorIdentifier),
}

impl DirectoryTabColor {
    pub(crate) fn ansi_color(self) -> Option<AnsiColorIdentifier> {
        match self {
            DirectoryTabColor::Color(c) => Some(c),
            DirectoryTabColor::Suppressed | DirectoryTabColor::Unassigned => None,
        }
    }
}

/// User-configured directory→color mappings for tab coloring.
///
/// Keys are directory paths (as strings). Values indicate the color state:
/// - `Suppressed`: directory was explicitly removed by the user via the per-row X button.
///   Retained so `color_for_directory` can shadow broader prefix matches, and for
///   backwards compatibility with settings files written by older versions.
/// - `Unassigned`: directory is tracked but has no specific color.
/// - `Color(c)`: directory is tracked with the given color.
#[derive(
    Default,
    Debug,
    Clone,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Eq,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(description = "Mapping of directory paths to their tab color assignments.")]
pub struct DirectoryTabColors(pub(crate) HashMap<String, DirectoryTabColor>);

settings::macros::implement_setting_for_enum!(
    DirectoryTabColors,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Never,
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "appearance.tabs.directory_tab_colors",
    max_table_depth: 0,
    description: "Mapping of directory paths to their tab color assignments.",
    feature_flag: warp_core::features::FeatureFlag::DirectoryTabColors,
);

impl DirectoryTabColors {
    /// Returns the configured tab color for a directory using longest-prefix matching.
    /// Returns `None` if no configured directory is a prefix of `dir`.
    pub fn color_for_directory(&self, canonical_dir: &Path) -> Option<DirectoryTabColor> {
        self.0
            .iter()
            .filter_map(|(configured_path, color)| {
                let configured = Path::new(configured_path);
                match color {
                    DirectoryTabColor::Suppressed => None,
                    _ => canonical_dir
                        .starts_with(configured)
                        .then_some((configured, *color)),
                }
            })
            .max_by_key(|(configured, _)| configured.as_os_str().len())
            .map(|(_, color)| color)
    }

    /// Returns a new value with the given directory's color updated.
    pub fn with_color(&self, path: &Path, color: DirectoryTabColor) -> Self {
        let mut map = self.0.clone();
        map.insert(canonical_directory_key(path), color);
        Self(map)
    }
}

/// Canonicalizes `path` into the string key used in [`DirectoryTabColors`].
pub fn canonical_directory_key(path: &Path) -> String {
    dunce::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .to_string()
}

#[derive(
    Clone,
    Debug,
    Default,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Eq,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "Configuration for the header toolbar chips in the vertical tab panel header.",
    rename_all = "snake_case"
)]
pub enum HeaderToolbarChipSelection {
    #[default]
    Default,
    Custom {
        left: Vec<super::header_toolbar_item::HeaderToolbarItemKind>,
        right: Vec<super::header_toolbar_item::HeaderToolbarItemKind>,
    },
}

impl HeaderToolbarChipSelection {
    pub fn left_items(&self) -> Vec<super::header_toolbar_item::HeaderToolbarItemKind> {
        use super::header_toolbar_item::HeaderToolbarItemKind;
        match self {
            Self::Default => HeaderToolbarItemKind::default_left(),
            Self::Custom { left, .. } => left.clone(),
        }
    }

    pub fn right_items(&self) -> Vec<super::header_toolbar_item::HeaderToolbarItemKind> {
        use super::header_toolbar_item::HeaderToolbarItemKind;
        match self {
            Self::Default => HeaderToolbarItemKind::default_right(),
            Self::Custom { right, .. } => right.clone(),
        }
    }

    pub fn contains_item(&self, item: &super::header_toolbar_item::HeaderToolbarItemKind) -> bool {
        self.left_items().contains(item) || self.right_items().contains(item)
    }
}

settings::macros::implement_setting_for_enum!(
    HeaderToolbarChipSelection,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Globally(RespectUserSyncSetting::Yes),
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "appearance.tabs.header_toolbar_chip_selection",
    description: "Configuration for the header toolbar chips in the vertical tab panel header.",
);

#[derive(
    Default,
    Debug,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Copy,
    Clone,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "Display mode for the vertical tab bar.",
    rename_all = "snake_case"
)]
pub enum VerticalTabsViewMode {
    #[default]
    Compact,
    Expanded,
}

settings::macros::implement_setting_for_enum!(
    VerticalTabsViewMode,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Globally(RespectUserSyncSetting::Yes),
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "appearance.vertical_tabs.view_mode",
    description: "Display mode for the vertical tab bar.",
);

/// Zarp: which palette the framed sidebar paints. The design is a light lavender panel next to
/// a dark terminal, so the sidebar no longer follows the theme by default.
#[derive(
    Default,
    Debug,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Copy,
    Clone,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "The sidebar's palette: light, dark, or following the theme.",
    rename_all = "snake_case"
)]
pub enum SidebarScheme {
    #[default]
    Light,
    Dark,
    Theme,
}

settings::macros::implement_setting_for_enum!(
    SidebarScheme,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Never,
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "appearance.vertical_tabs.sidebar_scheme",
    description: "The sidebar's palette: light (the Zarp design), dark, or theme (light or dark after the active theme).",
);

#[derive(
    Default,
    Debug,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Copy,
    Clone,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "Granularity of rows displayed in the vertical tabs panel.",
    rename_all = "snake_case"
)]
pub enum VerticalTabsDisplayGranularity {
    Panes,
    // Harp: one row per tab. Panes boxed the active tab in a square grey fill and turned a tab
    // rename into a heading above the row, and the framed sidebar has no switch to leave it.
    #[default]
    Tabs,
}

settings::macros::implement_setting_for_enum!(
    VerticalTabsDisplayGranularity,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Globally(RespectUserSyncSetting::Yes),
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "appearance.vertical_tabs.display_granularity",
    description: "Granularity of rows displayed in the vertical tabs panel.",
);

#[derive(
    Default,
    Debug,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Copy,
    Clone,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "Tab item display mode in vertical tabs.",
    rename_all = "snake_case"
)]
pub enum VerticalTabsTabItemMode {
    #[default]
    FocusedSession,
    Summary,
}

settings::macros::implement_setting_for_enum!(
    VerticalTabsTabItemMode,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Globally(RespectUserSyncSetting::Yes),
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "appearance.vertical_tabs.tab_item_mode",
    description: "Tab item display mode in vertical tabs.",
);

#[derive(
    Default,
    Debug,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Copy,
    Clone,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "Primary information displayed on vertical tabs.",
    rename_all = "snake_case"
)]
pub enum VerticalTabsPrimaryInfo {
    #[default]
    Command,
    WorkingDirectory,
    Branch,
}

settings::macros::implement_setting_for_enum!(
    VerticalTabsPrimaryInfo,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Globally(RespectUserSyncSetting::Yes),
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "appearance.vertical_tabs.primary_info",
    description: "The primary information displayed on vertical tabs.",
);

#[derive(
    Default,
    Debug,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Copy,
    Clone,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "Subtitle shown on compact vertical tabs.",
    rename_all = "snake_case"
)]
pub enum VerticalTabsCompactSubtitle {
    #[default]
    Branch,
    WorkingDirectory,
    Command,
}

settings::macros::implement_setting_for_enum!(
    VerticalTabsCompactSubtitle,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Globally(RespectUserSyncSetting::Yes),
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "appearance.vertical_tabs.compact_subtitle",
    description: "Subtitle shown on compact vertical tabs.",
);

/// Zarp: what a session row's badge shows about its Claude Code session.
#[derive(
    Default,
    Debug,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Copy,
    Clone,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "The badge after a Claude Code session's title: model and context used, model only, model and cost, or none.",
    rename_all = "snake_case"
)]
pub enum SessionBadge {
    #[default]
    ModelContext,
    Model,
    ModelCost,
    Off,
}

settings::macros::implement_setting_for_enum!(
    SessionBadge,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Never,
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "appearance.vertical_tabs.session_badge",
    description: "The badge after a Claude Code session's title in the sidebar: model_context (\"Fable 5.1 · 25%\"), model, model_cost, or off. Read from the status line Zarp sets for Claude Code.",
);

/// Zarp: what a favourite project carries: a name, a folder, an optional emoji shown before the
/// name, and an optional local site address (`dev_url`).
#[derive(
    Debug,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    Clone,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(description = "A favourite project inside a folder of the sidebar's favorites.")]
pub struct ProjectEntry {
    #[schemars(description = "Name shown in the sidebar.")]
    pub name: String,
    #[schemars(description = "Folder of the project.")]
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Emoji shown before the name instead of the folder icon.")]
    pub emoji: Option<String>,
    /// Ignored: the dev server command of an earlier Zarp. Read so old settings still load,
    /// never written back.
    #[serde(default, skip_serializing)]
    #[schemars(skip)]
    pub dev_command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Address of the project's local site, opened in the default browser by the row's play button."
    )]
    pub dev_url: Option<String>,
}

impl ProjectEntry {
    /// A new entry named after its folder.
    pub fn for_folder(path: String) -> Self {
        let name = Path::new(&path)
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| path.clone());
        Self {
            name,
            path,
            emoji: None,
            dev_command: None,
            dev_url: None,
        }
    }

    pub fn emoji(&self) -> Option<&str> {
        self.emoji
            .as_deref()
            .map(str::trim)
            .filter(|emoji| !emoji.is_empty())
    }

    pub fn dev_url(&self) -> Option<&str> {
        self.dev_url
            .as_deref()
            .map(str::trim)
            .filter(|url| !url.is_empty())
    }
}

/// Zarp: an item of the sidebar's "Favorites" section: a project, or a folder (`folder`) that
/// lists the projects in `projects`, one level deep. A folder has no `path`.
///
/// An earlier Zarp hung "apps" under a project instead (`apps`): such an item is read as a folder
/// of the same name (`FavouriteProjects::items`) and written back that way.
#[derive(
    Debug,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    Clone,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "A favourite project, or a folder of favourite projects, shown in the sidebar."
)]
pub struct FavouriteProject {
    #[schemars(description = "Name shown in the sidebar.")]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[schemars(description = "Folder of the project (none for a folder of favorites).")]
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Emoji shown before the name instead of the folder icon.")]
    pub emoji: Option<String>,
    /// Ignored: the dev server command of an earlier Zarp. Read so old settings still load,
    /// never written back.
    #[serde(default, skip_serializing)]
    #[schemars(skip)]
    pub dev_command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Address of the project's local site, opened in the default browser by the row's play button."
    )]
    pub dev_url: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[schemars(
        description = "Whether this is a folder grouping the projects listed in `projects`."
    )]
    pub folder: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(description = "The projects inside a folder.")]
    pub projects: Vec<ProjectEntry>,
    /// The apps of an earlier Zarp, turned into a folder when read (`FavouriteProjects::items`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(skip)]
    pub apps: Vec<ProjectEntry>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[schemars(description = "Whether the folder's projects are folded away.")]
    pub collapsed: bool,
}

impl FavouriteProject {
    pub fn for_folder(path: String) -> Self {
        Self::from_entry(ProjectEntry::for_folder(path))
    }

    pub fn from_entry(entry: ProjectEntry) -> Self {
        Self {
            name: entry.name,
            path: entry.path,
            emoji: entry.emoji,
            dev_command: entry.dev_command,
            dev_url: entry.dev_url,
            folder: false,
            projects: Vec::new(),
            apps: Vec::new(),
            collapsed: false,
        }
    }

    /// An empty folder of favorites.
    pub fn new_folder(name: String) -> Self {
        Self {
            name,
            path: String::new(),
            emoji: None,
            dev_command: None,
            dev_url: None,
            folder: true,
            projects: Vec::new(),
            apps: Vec::new(),
            collapsed: false,
        }
    }

    pub fn is_folder(&self) -> bool {
        self.folder
    }

    /// The item's own row: the project, or the folder's name and emoji.
    pub fn entry(&self) -> ProjectEntry {
        ProjectEntry {
            name: self.name.clone(),
            path: self.path.clone(),
            emoji: self.emoji.clone(),
            dev_command: self.dev_command.clone(),
            dev_url: self.dev_url.clone(),
        }
    }

    pub fn set_entry(&mut self, entry: ProjectEntry) {
        self.name = entry.name;
        self.path = entry.path;
        self.emoji = entry.emoji;
        self.dev_command = entry.dev_command;
        self.dev_url = entry.dev_url;
    }

    /// A project of an earlier Zarp with apps becomes a folder of the same name, emoji and fold
    /// state, holding the project itself first (unless one of its apps is the same folder) and
    /// then its apps. Anything else is returned as is.
    fn migrate_apps(mut self) -> Self {
        if self.folder || self.apps.is_empty() {
            self.apps.clear();
            return self;
        }
        let apps = std::mem::take(&mut self.apps);
        let mut projects = Vec::with_capacity(apps.len() + 1);
        if !self.path.is_empty() && !apps.iter().any(|app| app.path == self.path) {
            projects.push(self.entry());
        }
        projects.extend(apps);
        let mut folder = Self::new_folder(self.name.clone());
        folder.emoji = self.emoji;
        folder.collapsed = self.collapsed;
        folder.projects = projects;
        folder
    }
}

#[derive(
    Default,
    Debug,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    Clone,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "Favorites listed at the top of the sidebar: projects and folders of projects."
)]
pub struct FavouriteProjects(pub Vec<FavouriteProject>);

impl FavouriteProjects {
    /// The items as the sidebar shows them, the apps of an earlier Zarp turned into folders.
    pub fn items(&self) -> Vec<FavouriteProject> {
        self.0
            .iter()
            .cloned()
            .map(FavouriteProject::migrate_apps)
            .collect()
    }

    /// Every project, at the top level or inside a folder, in sidebar order.
    pub fn all_projects(&self) -> Vec<ProjectEntry> {
        self.items()
            .into_iter()
            .flat_map(|item| {
                if item.is_folder() {
                    item.projects
                } else {
                    vec![item.entry()]
                }
            })
            .collect()
    }
}

/// Zarp: takes the project `target` out of `items`: out of its folder, or off the top level.
/// A folder is not a project: `None`.
pub fn take_favourite_project(
    items: &mut Vec<FavouriteProject>,
    target: ProjectRef,
) -> Option<ProjectEntry> {
    let item = items.get_mut(target.item)?;
    match target.child {
        Some(child) => (child < item.projects.len()).then(|| item.projects.remove(child)),
        None if item.is_folder() => None,
        None => Some(items.remove(target.item).entry()),
    }
}

/// Zarp: moves the project `target` to the end of the folder of favorites `folder` (unfolding
/// it; a project already there is not added twice), or with `None` out of its folder, right under
/// it. Whether `items` changed.
pub fn move_favourite_project(
    items: &mut Vec<FavouriteProject>,
    target: ProjectRef,
    folder: Option<usize>,
) -> bool {
    if let Some(folder) = folder
        && (target.child.is_some() && folder == target.item
            || !items.get(folder).is_some_and(FavouriteProject::is_folder))
    {
        return false;
    }
    if folder.is_none() && target.child.is_none() {
        return false;
    }
    let Some(entry) = take_favourite_project(items, target) else {
        return false;
    };
    match folder {
        Some(folder) => {
            // Taking a top-level project off the list moves the items after it up by one.
            let folder = if target.child.is_none() && folder > target.item {
                folder - 1
            } else {
                folder
            };
            let item = &mut items[folder];
            item.collapsed = false;
            if !item
                .projects
                .iter()
                .any(|project| project.path == entry.path)
            {
                item.projects.push(entry);
            }
        }
        None => {
            let at = (target.item + 1).min(items.len());
            items.insert(at, FavouriteProject::from_entry(entry));
        }
    }
    true
}

/// Zarp: removes a project, or a folder of favorites whose projects then take its place at the
/// top level: nothing but the folder itself goes. Whether `items` changed.
pub fn remove_favourite(items: &mut Vec<FavouriteProject>, target: ProjectRef) -> bool {
    if target.item >= items.len() {
        return false;
    }
    match target.child {
        Some(child) => {
            let item = &mut items[target.item];
            if child >= item.projects.len() {
                return false;
            }
            item.projects.remove(child);
        }
        None => {
            let item = items.remove(target.item);
            if item.is_folder() {
                let freed = item.projects.into_iter().map(FavouriteProject::from_entry);
                items.splice(target.item..target.item, freed);
            }
        }
    }
    true
}

settings::macros::implement_setting_for_enum!(
    FavouriteProjects,
    TabSettings,
    SupportedPlatforms::ALL,
    SyncToCloud::Never,
    surface: settings::SettingSurfaces::GUI,
    private: false,
    toml_path: "appearance.vertical_tabs.favourite_projects",
    max_table_depth: 0,
    description: "Favorites listed at the top of the sidebar: projects (name, folder, optional emoji and local site address) and folders of projects (`folder = true`, name, emoji, `projects`).",
);

define_settings_group!(TabSettings, settings: [
    show_indicators: ShowIndicatorsButton {
        type: bool,
        default: true,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "appearance.tabs.show_indicators_button",
        description: "Whether to show activity indicators on tabs.",
    },
    show_code_review_button: ShowCodeReviewButton {
        type: bool,
        default: true,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "code.editor.show_code_review_button",
        description: "Whether to show the code review button on tabs.",
    },
    show_code_review_diff_stats: ShowCodeReviewDiffStats {
        type: bool,
        default: true,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "code.editor.show_code_review_diff_stats",
        description: "Whether to show lines added/removed counts on the code review button.",
    },
    preserve_active_tab_color: PreserveActiveTabColor {
        type: bool,
        default: false,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "appearance.tabs.preserve_active_tab_color",
        description: "Whether to preserve the active tab's color when switching tabs.",
    },
    use_vertical_tabs: UseVerticalTabs {
        type: bool,
        // Harp: the sidebar is the product, and without Warp's onboarding nothing else turns it on.
        default: true,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "appearance.vertical_tabs.enabled",
        description: "Whether to display tabs vertically instead of horizontally.",
    },
    show_vertical_tab_panel_in_restored_windows: ShowVerticalTabPanelInRestoredWindows {
        type: bool,
        default: false,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "appearance.vertical_tabs.show_panel_in_restored_windows",
        description: "When restoring a window, open the vertical tabs panel even if it was closed when the session was saved.",
    },
    hide_title_bar_search_bar_in_vertical_tabs: HideTitleBarSearchBarInVerticalTabs {
        type: bool,
        default: false,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "appearance.vertical_tabs.hide_title_bar_search_bar",
        description: "When using the vertical tab layout, hide the search bar in the title bar. Search stays available via the command palette and keyboard shortcuts.",
    },
    use_latest_user_prompt_as_conversation_title_in_tab_names: UseLatestUserPromptAsConversationTitleInTabNames {
        type: bool,
        default: false,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "appearance.vertical_tabs.use_latest_prompt_as_title",
        description: "Whether vertical tab names for agent conversations use the latest user prompt.",
    },
    vertical_tabs_display_granularity: VerticalTabsDisplayGranularity,
    vertical_tabs_tab_item_mode: VerticalTabsTabItemMode,
    vertical_tabs_view_mode: VerticalTabsViewMode,
    sidebar_scheme: SidebarScheme,
    favourite_projects: FavouriteProjects,
    session_badge: SessionBadge,
    vertical_tabs_primary_info: VerticalTabsPrimaryInfo,
    vertical_tabs_compact_subtitle: VerticalTabsCompactSubtitle,
    vertical_tabs_show_pr_link: VerticalTabsShowPrLink {
        type: bool,
        default: true,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "appearance.vertical_tabs.show_pr_link",
        description: "Whether to show PR links on vertical tabs.",
    },
    vertical_tabs_show_diff_stats: VerticalTabsShowDiffStats {
        type: bool,
        default: true,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "appearance.vertical_tabs.show_diff_stats",
        description: "Whether to show diff stats on vertical tabs.",
    },
    vertical_tabs_show_details_on_hover: VerticalTabsShowDetailsOnHover {
        type: bool,
        default: true,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "appearance.vertical_tabs.show_details_on_hover",
        description: "Whether to show a details sidecar when hovering over a vertical tab.",
    },
    // On by default so the sidebar offers everything Warp's tab bar does; turning it off keeps
    // only the everyday entries.
    vertical_tabs_full_tab_menu: VerticalTabsFullTabMenu {
        type: bool,
        default: true,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        surface: settings::SettingSurfaces::GUI,
        private: false,
        storage_key: "VerticalTabsFullTabMenu",
        toml_path: "appearance.vertical_tabs.full_tab_menu",
        description: "Whether the vertical tabs' tab and group right-click menus show every entry (pin, share, copy, move, close others, save as launch configuration, colors) or only rename, move to group, read/unread, active/inactive and close.",
    },
    // Optional integrations of the framed sidebar; see README.md. Only the limit rings are on by
    // default (Harp: they read the agents' own files, so a fresh install shows them); the rest
    // starts no extra processes until turned on.
    limit_rings_enabled: LimitRingsEnabled {
        type: bool,
        default: true,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        surface: settings::SettingSurfaces::GUI,
        private: false,
        storage_key: "IntegrationsLimitRingsEnabled",
        toml_path: "integrations.limit_rings.enabled",
        description: "Whether the sidebar footer shows usage-limit rings for Claude Code and Codex, plus any provider in the optional JSON file.",
    },
    limit_rings_file: LimitRingsFile {
        type: String,
        default: String::new(),
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        surface: settings::SettingSurfaces::GUI,
        private: false,
        storage_key: "IntegrationsLimitRingsFile",
        toml_path: "integrations.limit_rings.file",
        description: "Path of an optional JSON file with more providers for the limit rings (a leading ~ is the home folder). Its entries replace Zarp's own readings of the same name.",
    },
    // Zarp: the footer shows one provider's usage, always; the hover card has its numbers.
    limit_rings_provider: LimitRingsProvider {
        type: String,
        default: "claude".to_string(),
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        surface: settings::SettingSurfaces::GUI,
        private: false,
        storage_key: "IntegrationsLimitRingsProvider",
        toml_path: "integrations.limit_rings.provider",
        description: "The provider whose usage the sidebar's footer shows (a case-insensitive part of its name, \"claude\" by default). Empty shows the first provider read.",
    },
    // Zarp: what Zarp runs to start Claude in a folder (a click on a favorite, "Open with
    // Claude", a project's worktree).
    claude_command: ClaudeCommand {
        type: String,
        default: "claude --dangerously-skip-permissions".to_string(),
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        surface: settings::SettingSurfaces::GUI,
        private: false,
        storage_key: "IntegrationsClaudeCommand",
        toml_path: "integrations.claude_command",
        description: "The command Zarp runs to start Claude Code from the sidebar's favorites (a click on a project, \"Open with Claude\", a new worktree). Default: claude --dangerously-skip-permissions.",
    },
    tmux_sync_enabled: TmuxSyncEnabled {
        type: bool,
        default: false,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        surface: settings::SettingSurfaces::GUI,
        private: false,
        storage_key: "IntegrationsTmuxSyncEnabled",
        toml_path: "integrations.tmux.enabled",
        description: "Whether sidebar tabs attached to tmux follow their session: name, group, inactive and unread flags, and agent detection.",
    },
    tmux_session_script: TmuxSessionScript {
        type: String,
        default: String::new(),
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        surface: settings::SettingSurfaces::GUI,
        private: false,
        storage_key: "IntegrationsTmuxSessionScript",
        toml_path: "integrations.tmux.session_script",
        description: "Optional script that renames and regroups tmux sessions instead of the built-in tmux commands. Empty uses the built-in commands.",
    },
    header_toolbar_chip_selection: HeaderToolbarChipSelection,
    new_tab_placement: NewTabPlacement,
    workspace_decoration_visibility: WorkspaceDecorationVisibility,
    close_button_position: TabCloseButtonPosition,
    directory_tab_colors: DirectoryTabColors,
]);

#[cfg(test)]
#[path = "tab_settings_tests.rs"]
mod tests;
