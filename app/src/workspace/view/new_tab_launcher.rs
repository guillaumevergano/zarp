//! Zarp: the page a new tab (⌘T, the sidebar's "+") opens on: the git repositories recently
//! worked in, newest first, to open in one click. It fills the terminal card until a repository is
//! picked or Escape asks for a plain shell. Typing filters the list; ↑ ↓ move the selection,
//! Enter opens a terminal in the repository, ⌘Enter opens it with Claude.
//!
//! The history is Warp's own project list (`ProjectManagementModel`, kept in its database):
//! "Open Repository" and the sidebar's projects add to it, and the workspace adds every repository
//! a terminal navigates into. Only folders that are still git repositories are listed.

use std::path::Path;

use chrono::{NaiveDateTime, Utc};
use pathfinder_color::ColorU;
use settings::Setting as _;
use warp_core::ui::Icon as WarpIcon;
use warp_core::ui::theme::Fill as WarpThemeFill;
use warp_editor::editor::NavigationKey;
use warpui::elements::{
    Border, ChildView, ConstrainedBox, Container, CornerRadius, CrossAxisAlignment, Element,
    Expanded, Flex, Hoverable, MainAxisSize, MouseStateHandle, Padding, ParentElement, Radius,
    Text,
};
use warpui::fonts::{Properties, Weight};
use warpui::platform::Cursor;
use warpui::prelude::Align;
use warpui::text_layout::ClipConfig;
use warpui::{AppContext, Entity, SingletonEntity, TypedActionView, View, ViewContext, ViewHandle};

use crate::appearance::Appearance;
use crate::editor::{
    EditorView, Event as EditorEvent, PropagateAndNoOpNavigationKeys, SingleLineEditorOptions,
    TextOptions,
};
use crate::projects::ProjectManagementModel;
use crate::workspace::tab_settings::TabSettings;

use super::vertical_tabs::sidebar;

/// How many repositories the page lists at most.
const MAX_ENTRIES: usize = 12;

/// The keys of the editor's `CmdEnter` (open with Claude) as each platform binds them.
const OPEN_WITH_CLAUDE_KEYS: &str = if cfg!(target_os = "macos") {
    "⌘↵"
} else {
    "Ctrl+Shift+↵"
};
const COLUMN_WIDTH: f32 = 560.;
const ROW_HEIGHT: f32 = 48.;

/// One repository on the page.
#[derive(Clone)]
struct Entry {
    path: String,
    name: String,
    /// "~/Developer/x" for paths under the home folder.
    display_path: String,
    emoji: Option<String>,
    /// "5m", "3h", "2d" since it was last opened.
    when: Option<String>,
}

pub struct NewTabLauncher {
    filter: ViewHandle<EditorView>,
    entries: Vec<Entry>,
    /// Index into the filtered list.
    selected: usize,
    /// One (row, Claude chip) pair per listed row.
    mouse_states: Vec<(MouseStateHandle, MouseStateHandle)>,
}

#[derive(Debug, Clone)]
pub enum NewTabLauncherAction {
    Open { index: usize, with_claude: bool },
}

pub enum NewTabLauncherEvent {
    /// Open `path` in place of the page; `with_claude` starts Claude in it.
    Open { path: String, with_claude: bool },
    /// Escape: keep the tab's own shell.
    Dismiss,
}

impl NewTabLauncher {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let font_family = Appearance::as_ref(ctx).ui_font_family();
        let filter = ctx.add_typed_action_view(move |ctx| {
            let options = SingleLineEditorOptions {
                text: TextOptions {
                    font_family_override: Some(font_family),
                    font_size_override: Some(14.),
                    ..Default::default()
                },
                propagate_and_no_op_vertical_navigation_keys:
                    PropagateAndNoOpNavigationKeys::Always,
                ..Default::default()
            };
            let mut editor = EditorView::single_line(options, ctx);
            editor.set_placeholder_text("Filter recent projects", ctx);
            editor
        });
        ctx.subscribe_to_view(&filter, |me, _, event, ctx| {
            me.handle_filter_event(event, ctx);
        });
        Self {
            filter,
            entries: Vec::new(),
            selected: 0,
            mouse_states: (0..MAX_ENTRIES).map(|_| Default::default()).collect(),
        }
    }

    /// Reads the history afresh, clears the filter and takes the keyboard.
    pub fn on_open(&mut self, ctx: &mut ViewContext<Self>) {
        self.entries = recent_entries(ctx);
        let font = sidebar::font(ctx);
        self.filter
            .update(ctx, |editor, ctx| editor.set_font_family(font, ctx));
        self.selected = 0;
        self.filter.update(ctx, |editor, ctx| {
            editor.clear_buffer_and_reset_undo_stack(ctx);
        });
        ctx.focus(&self.filter);
        ctx.notify();
    }

    fn visible(&self, app: &AppContext) -> Vec<Entry> {
        let query = self
            .filter
            .as_ref(app)
            .buffer_text(app)
            .trim()
            .to_lowercase();
        self.entries
            .iter()
            .filter(|entry| {
                query.is_empty()
                    || entry.name.to_lowercase().contains(&query)
                    || entry.display_path.to_lowercase().contains(&query)
            })
            .cloned()
            .collect()
    }

    fn open(&mut self, index: usize, with_claude: bool, ctx: &mut ViewContext<Self>) {
        if let Some(entry) = self.visible(ctx).get(index) {
            ctx.emit(NewTabLauncherEvent::Open {
                path: entry.path.clone(),
                with_claude,
            });
        }
    }

    fn handle_filter_event(&mut self, event: &EditorEvent, ctx: &mut ViewContext<Self>) {
        let count = self.visible(ctx).len();
        match event {
            EditorEvent::Enter => self.open(self.selected, false, ctx),
            EditorEvent::CmdEnter => self.open(self.selected, true, ctx),
            EditorEvent::Escape => ctx.emit(NewTabLauncherEvent::Dismiss),
            EditorEvent::Navigate(NavigationKey::Down) if count > 0 => {
                self.selected = (self.selected + 1) % count;
                ctx.notify();
            }
            EditorEvent::Navigate(NavigationKey::Up) if count > 0 => {
                self.selected = (self.selected + count - 1) % count;
                ctx.notify();
            }
            EditorEvent::Edited(_) => {
                self.selected = 0;
                ctx.notify();
            }
            _ => {}
        }
    }

    fn row(
        &self,
        index: usize,
        entry: Entry,
        selected: bool,
        colors: Colors,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let font = sidebar::font(app);
        let mono = Appearance::as_ref(app).monospace_font_family();
        let (row_state, chip_state) = self.mouse_states[index].clone();
        Hoverable::new(row_state, move |state| {
            let active = selected || state.is_hovered();
            let leading: Box<dyn Element> = match &entry.emoji {
                Some(emoji) => Text::new_inline(emoji.clone(), font, 17.).finish(),
                None => ConstrainedBox::new(
                    WarpIcon::Folder
                        .to_warpui_icon(WarpThemeFill::Solid(colors.sub))
                        .finish(),
                )
                .with_width(16.)
                .with_height(16.)
                .finish(),
            };
            let labels = Flex::column()
                .with_child(
                    Text::new_inline(entry.name.clone(), font, 14.)
                        .with_style(Properties::default().weight(Weight::Semibold))
                        .with_clip(ClipConfig::ellipsis())
                        .with_color(colors.ink)
                        .finish(),
                )
                .with_child(
                    Text::new_inline(entry.display_path.clone(), mono, 11.5)
                        .with_clip(ClipConfig::start())
                        .with_color(colors.sub)
                        .finish(),
                )
                .finish();
            let mut line = Flex::row()
                .with_main_axis_size(MainAxisSize::Max)
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_spacing(12.)
                .with_child(
                    ConstrainedBox::new(Align::new(leading).finish())
                        .with_width(22.)
                        .with_height(22.)
                        .finish(),
                )
                .with_child(Expanded::new(1., Align::new(labels).left().finish()).finish());
            if active {
                line.add_child(claude_chip(chip_state.clone(), index, colors, font));
            }
            if let Some(when) = &entry.when {
                line.add_child(
                    Text::new_inline(when.clone(), font, 12.)
                        .with_color(colors.sub)
                        .finish(),
                );
            }
            let container = Container::new(line.finish())
                .with_padding(Padding::uniform(0.).with_left(12.).with_right(12.))
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(10.)));
            let container = if active {
                container.with_background_color(colors.hover)
            } else {
                container
            };
            ConstrainedBox::new(container.finish())
                .with_height(ROW_HEIGHT)
                .finish()
        })
        .with_cursor(Cursor::PointingHand)
        .with_defer_events_to_children()
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(NewTabLauncherAction::Open {
                index,
                with_claude: false,
            });
        })
        .finish()
    }
}

/// The page sits on the terminal's card, so its colours follow the terminal theme.
#[derive(Clone, Copy)]
struct Colors {
    ink: ColorU,
    sub: ColorU,
    edge: ColorU,
    hover: ColorU,
}

impl Colors {
    fn new(app: &AppContext) -> Self {
        let ink = Appearance::as_ref(app).theme().foreground().into_solid();
        Self {
            ink,
            sub: alpha(ink, 0.62),
            edge: alpha(ink, 0.2),
            hover: alpha(ink, 0.08),
        }
    }
}

fn alpha(color: ColorU, factor: f32) -> ColorU {
    ColorU {
        a: (color.a as f32 * factor).round() as u8,
        ..color
    }
}

/// "Claude" on the hovered or selected row: opens the repository with Claude started in it.
fn claude_chip(
    mouse_state: MouseStateHandle,
    index: usize,
    colors: Colors,
    font: warpui::fonts::FamilyId,
) -> Box<dyn Element> {
    Hoverable::new(mouse_state, move |state| {
        let background = if state.is_hovered() {
            alpha(colors.ink, 0.22)
        } else {
            alpha(colors.ink, 0.12)
        };
        Container::new(
            Text::new_inline(format!("Claude  {OPEN_WITH_CLAUDE_KEYS}"), font, 12.)
                .with_color(colors.ink)
                .finish(),
        )
        .with_padding(Padding::uniform(4.).with_left(10.).with_right(10.))
        .with_background_color(background)
        .with_border(Border::all(1.).with_border_color(colors.edge))
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(999.)))
        .finish()
    })
    .with_cursor(Cursor::PointingHand)
    .on_click(move |ctx, _, _| {
        ctx.dispatch_typed_action(NewTabLauncherAction::Open {
            index,
            with_claude: true,
        });
    })
    .finish()
}

/// The history, newest first: folders that still hold a git repository, the home folder left
/// out. A favourite project lends its name and emoji.
fn recent_entries(app: &AppContext) -> Vec<Entry> {
    let favourites: Vec<_> = TabSettings::as_ref(app)
        .favourite_projects
        .value()
        .0
        .iter()
        .flat_map(|project| std::iter::once(project.entry()).chain(project.apps.iter().cloned()))
        .collect();
    let home = dirs::home_dir();
    let now = Utc::now().naive_utc();
    let mut projects: Vec<_> = ProjectManagementModel::as_ref(app)
        .all_projects()
        .cloned()
        .collect();
    projects.sort_by(|a, b| {
        let key = |p: &crate::persistence::model::Project| p.last_opened_ts.unwrap_or(p.added_ts);
        key(b).cmp(&key(a))
    });
    projects
        .into_iter()
        .filter(|project| {
            let path = Path::new(&project.path);
            Some(path) != home.as_deref() && path.join(".git").exists()
        })
        .take(MAX_ENTRIES)
        .map(|project| {
            let favourite = favourites
                .iter()
                .find(|entry| Path::new(&entry.path) == Path::new(&project.path));
            let name = favourite
                .map(|entry| entry.name.clone())
                .unwrap_or_else(|| {
                    Path::new(&project.path)
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_else(|| project.path.clone())
                });
            Entry {
                display_path: tilde(&project.path, home.as_deref()),
                emoji: favourite.and_then(|entry| entry.emoji().map(str::to_owned)),
                when: project.last_opened_ts.map(|ts| since(ts, now)),
                name,
                path: project.path,
            }
        })
        .collect()
}

fn tilde(path: &str, home: Option<&Path>) -> String {
    match home.and_then(|home| Path::new(path).strip_prefix(home).ok()) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.to_owned(),
    }
}

/// "now", "12m", "3h", "5d", "6w".
fn since(then: NaiveDateTime, now: NaiveDateTime) -> String {
    let minutes = (now - then).num_minutes().max(0);
    match minutes {
        0 => "now".to_owned(),
        m if m < 60 => format!("{m}m"),
        m if m < 60 * 24 => format!("{}h", m / 60),
        m if m < 60 * 24 * 14 => format!("{}d", m / (60 * 24)),
        m => format!("{}w", m / (60 * 24 * 7)),
    }
}

impl Entity for NewTabLauncher {
    type Event = NewTabLauncherEvent;
}

impl View for NewTabLauncher {
    fn ui_name() -> &'static str {
        "NewTabLauncher"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let colors = Colors::new(app);
        let font = sidebar::font(app);
        let entries = self.visible(app);
        let selected = self.selected.min(entries.len().saturating_sub(1));

        let title = Text::new_inline("Open a recent project".to_owned(), font, 20.)
            .with_style(Properties::default().weight(Weight::Semibold))
            .with_color(colors.ink)
            .finish();
        let filter = Container::new(ChildView::new(&self.filter).finish())
            .with_padding(Padding::uniform(10.).with_left(12.).with_right(12.))
            .with_border(Border::all(1.).with_border_color(colors.edge))
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(10.)))
            .finish();

        let mut column = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_spacing(4.)
            .with_child(
                Container::new(title)
                    .with_padding(Padding::uniform(0.).with_left(12.))
                    .with_margin_bottom(12.)
                    .finish(),
            )
            .with_child(Container::new(filter).with_margin_bottom(10.).finish());
        if entries.is_empty() {
            let message = if self.entries.is_empty() {
                "No recent projects yet. Repositories you open in Zarp will show up here."
            } else {
                "No project matches."
            };
            column.add_child(
                Container::new(
                    Text::new(message.to_owned(), font, 13.)
                        .with_color(colors.sub)
                        .finish(),
                )
                .with_padding(Padding::uniform(12.))
                .finish(),
            );
        }
        for (index, entry) in entries.into_iter().enumerate() {
            column.add_child(self.row(index, entry, index == selected, colors, app));
        }
        column.add_child(
            Container::new(
                Text::new_inline(
                    format!(
                        "↑ ↓ choose · ↵ open · {OPEN_WITH_CLAUDE_KEYS} open with Claude · esc plain shell"
                    ),
                    font,
                    12.,
                )
                .with_color(colors.sub)
                .finish(),
            )
            .with_margin_top(10.)
            .with_padding(Padding::uniform(0.).with_left(12.))
            .finish(),
        );

        Container::new(
            Align::new(
                ConstrainedBox::new(column.finish())
                    .with_max_width(COLUMN_WIDTH)
                    .finish(),
            )
            .top_center()
            .finish(),
        )
        .with_padding(Padding::uniform(24.).with_top(56.))
        .finish()
    }
}

impl TypedActionView for NewTabLauncher {
    type Action = NewTabLauncherAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        match action {
            NewTabLauncherAction::Open { index, with_claude } => {
                self.open(*index, *with_claude, ctx)
            }
        }
    }
}
