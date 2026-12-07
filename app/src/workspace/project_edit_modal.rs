//! Zarp: the modal that edits a favorite: a project's name, emoji and the address of its local
//! site, or a folder of favorites' name and emoji. Tab moves between the fields, Enter saves,
//! Escape cancels.

use warp_editor::editor::NavigationKey;
use warpui::elements::{
    ChildView, Container, CrossAxisAlignment, Empty, Expanded, Flex, MainAxisSize,
    MouseStateHandle, ParentElement, Text,
};
use warpui::ui_components::button::ButtonVariant;
use warpui::ui_components::components::{Coords, UiComponent, UiComponentStyles};
use warpui::{
    AppContext, Element, Entity, SingletonEntity, TypedActionView, View, ViewContext, ViewHandle,
};

use crate::appearance::Appearance;
use crate::editor::{
    EditorView, Event as EditorEvent, PropagateAndNoOpNavigationKeys, SingleLineEditorOptions,
    TextOptions,
};
use crate::workspace::tab_settings::ProjectEntry;

const LABEL_FONT_SIZE: f32 = 12.;
const FIELD_GAP: f32 = 14.;

pub struct ProjectEditModal {
    name_editor: ViewHandle<EditorView>,
    emoji_editor: ViewHandle<EditorView>,
    url_editor: ViewHandle<EditorView>,
    folder: String,
    /// Editing a folder of favorites: no path, no local site.
    is_folder: bool,
    cancel_button_mouse_state: MouseStateHandle,
    submit_button_mouse_state: MouseStateHandle,
}

#[derive(Debug)]
pub enum ProjectEditModalAction {
    Cancel,
    Submit,
}

pub enum ProjectEditModalEvent {
    Close,
    /// The fields as typed; empty ones clear the value (the name falls back to the folder).
    Submit {
        name: String,
        emoji: String,
        url: String,
    },
}

/// The emoji field's hint, with the system's emoji picker shortcut.
const EMOJI_PLACEHOLDER: &str = if cfg!(target_os = "macos") {
    "🎮  (⌃⌘Space opens the emoji picker)"
} else if cfg!(windows) {
    "🎮  (Win+. opens the emoji picker)"
} else {
    "🎮"
};

impl ProjectEditModal {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let name_editor = Self::add_editor("Name", ctx);
        let emoji_editor = Self::add_editor(EMOJI_PLACEHOLDER, ctx);
        let url_editor = Self::add_editor("http://localhost:5173", ctx);
        Self {
            name_editor,
            emoji_editor,
            url_editor,
            folder: String::new(),
            is_folder: false,
            cancel_button_mouse_state: Default::default(),
            submit_button_mouse_state: Default::default(),
        }
    }

    fn add_editor(
        placeholder: &'static str,
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<EditorView> {
        let font_family = Appearance::as_ref(ctx).ui_font_family();
        let editor = ctx.add_typed_action_view(move |ctx| {
            let options = SingleLineEditorOptions {
                text: TextOptions {
                    font_family_override: Some(font_family),
                    ..Default::default()
                },
                propagate_and_no_op_vertical_navigation_keys:
                    PropagateAndNoOpNavigationKeys::Always,
                ..Default::default()
            };
            let mut editor = EditorView::single_line(options, ctx);
            editor.set_placeholder_text(placeholder, ctx);
            editor
        });
        ctx.subscribe_to_view(&editor, |me, source, event, ctx| {
            me.handle_editor_event(&source, event, ctx);
        });
        editor
    }

    /// Shows the entry's values, the name selected so typing replaces it. A folder of favorites
    /// (`is_folder`) has only a name and an emoji.
    pub fn on_open(&mut self, entry: &ProjectEntry, is_folder: bool, ctx: &mut ViewContext<Self>) {
        self.folder = entry.path.clone();
        self.is_folder = is_folder;
        Self::fill(&self.name_editor, Some(&entry.name), ctx);
        Self::fill(&self.emoji_editor, entry.emoji(), ctx);
        Self::fill(&self.url_editor, entry.dev_url(), ctx);
        ctx.focus(&self.name_editor);
        ctx.notify();
    }

    pub fn on_close(&mut self, ctx: &mut ViewContext<Self>) {
        for editor in [&self.name_editor, &self.emoji_editor, &self.url_editor] {
            editor.update(ctx, |editor, ctx| {
                editor.clear_buffer_and_reset_undo_stack(ctx);
            });
        }
    }

    fn fill(editor: &ViewHandle<EditorView>, value: Option<&str>, ctx: &mut ViewContext<Self>) {
        editor.update(ctx, |editor, ctx| {
            editor.clear_buffer_and_reset_undo_stack(ctx);
            if let Some(value) = value {
                editor.insert_selected_text(value, ctx);
            }
        });
    }

    /// The fields shown, in Tab order.
    fn editors(&self) -> Vec<ViewHandle<EditorView>> {
        let mut editors = vec![self.name_editor.clone(), self.emoji_editor.clone()];
        if !self.is_folder {
            editors.push(self.url_editor.clone());
        }
        editors
    }

    fn submit(&mut self, ctx: &mut ViewContext<Self>) {
        let name = self.name_editor.as_ref(ctx).buffer_text(ctx);
        let emoji = self.emoji_editor.as_ref(ctx).buffer_text(ctx);
        let url = self.url_editor.as_ref(ctx).buffer_text(ctx);
        ctx.emit(ProjectEditModalEvent::Submit { name, emoji, url });
    }

    fn cancel(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.emit(ProjectEditModalEvent::Close);
    }

    /// Tab and Shift-Tab cycle through the fields.
    fn focus_neighbour(
        &self,
        source: &ViewHandle<EditorView>,
        step: isize,
        ctx: &mut ViewContext<Self>,
    ) {
        let editors = self.editors();
        let Some(position) = editors.iter().position(|editor| editor == source) else {
            return;
        };
        let next = (position as isize + step).rem_euclid(editors.len() as isize) as usize;
        ctx.focus(&editors[next]);
    }

    fn handle_editor_event(
        &mut self,
        source: &ViewHandle<EditorView>,
        event: &EditorEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            EditorEvent::Enter => self.submit(ctx),
            EditorEvent::Escape => self.cancel(ctx),
            EditorEvent::Navigate(NavigationKey::Tab) => self.focus_neighbour(source, 1, ctx),
            EditorEvent::Navigate(NavigationKey::ShiftTab) => self.focus_neighbour(source, -1, ctx),
            EditorEvent::Edited(_) => ctx.notify(),
            _ => {}
        }
    }

    fn field(
        &self,
        label: &str,
        editor: &ViewHandle<EditorView>,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);
        let theme = appearance.theme();
        let label = Text::new(
            label.to_owned(),
            appearance.ui_font_family(),
            LABEL_FONT_SIZE,
        )
        .with_color(theme.active_ui_text_color().into())
        .finish();
        Container::new(
            Flex::column()
                .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
                .with_child(Container::new(label).with_margin_bottom(4.).finish())
                .with_child(ChildView::new(editor).finish())
                .finish(),
        )
        .with_margin_bottom(FIELD_GAP)
        .finish()
    }
}

impl Entity for ProjectEditModal {
    type Event = ProjectEditModalEvent;
}

impl View for ProjectEditModal {
    fn ui_name() -> &'static str {
        "ProjectEditModal"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);
        let theme = appearance.theme();
        let folder = Text::new(
            self.folder.clone(),
            appearance.ui_font_family(),
            LABEL_FONT_SIZE,
        )
        .with_color(theme.nonactive_ui_text_color().into())
        .finish();
        let button_style = UiComponentStyles {
            font_size: Some(14.),
            padding: Some(Coords::uniform(8.).left(12.).right(12.)),
            ..Default::default()
        };
        let buttons_row = Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(Expanded::new(1., Empty::new().finish()).finish())
            .with_child(
                appearance
                    .ui_builder()
                    .button(
                        ButtonVariant::Secondary,
                        self.cancel_button_mouse_state.clone(),
                    )
                    .with_text_label("Cancel".to_string())
                    .with_style(button_style)
                    .build()
                    .on_click(move |ctx, _, _| {
                        ctx.dispatch_typed_action(ProjectEditModalAction::Cancel);
                    })
                    .finish(),
            )
            .with_child(
                Container::new(
                    appearance
                        .ui_builder()
                        .button(
                            ButtonVariant::Accent,
                            self.submit_button_mouse_state.clone(),
                        )
                        .with_text_label("Save".to_string())
                        .with_style(button_style)
                        .build()
                        .on_click(move |ctx, _, _| {
                            ctx.dispatch_typed_action(ProjectEditModalAction::Submit);
                        })
                        .finish(),
                )
                .with_margin_left(12.)
                .finish(),
            )
            .finish();
        let mut column = Flex::column().with_cross_axis_alignment(CrossAxisAlignment::Stretch);
        if !self.is_folder {
            column.add_child(
                Container::new(folder)
                    .with_margin_bottom(FIELD_GAP)
                    .finish(),
            );
        }
        column.add_child(self.field("Name", &self.name_editor, app));
        column.add_child(self.field("Emoji (optional)", &self.emoji_editor, app));
        if !self.is_folder {
            column.add_child(self.field(
                "Local URL (optional, opened in your browser by ▶)",
                &self.url_editor,
                app,
            ));
        }
        column
            .with_child(Container::new(buttons_row).with_margin_top(10.).finish())
            .finish()
    }
}

impl TypedActionView for ProjectEditModal {
    type Action = ProjectEditModalAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        match action {
            ProjectEditModalAction::Cancel => self.cancel(ctx),
            ProjectEditModalAction::Submit => self.submit(ctx),
        }
    }
}
