//! Zarp: trash and stop icons at the end of Claude Code's input line.
//!
//! Claude Code draws its own input box in the terminal: a `────` rule, the `❯ ` line (and the
//! message's further lines), another `────` rule. Zarp finds that box in the running block's
//! output, remembers where the `❯` line is painted, and puts two icons at its right end: the
//! trash clears the whole message, the stop interrupts Claude. Both only send keys to the agent,
//! like the user would.

use crate::terminal::model::grid::Dimensions as _;
use warp_terminal::model::blockgrid::BlockGrid;
use warpui::elements::{
    Border, ConstrainedBox, Container, CornerRadius, CrossAxisAlignment, Flex, Hoverable,
    MainAxisSize, MouseStateHandle, ParentElement, Radius, Text,
};
use warpui::fonts::FamilyId;
use warpui::platform::Cursor;
use warpui::{Element, EntityId};

use pathfinder_color::ColorU;

use super::TerminalAction;

/// How far up from the bottom of the output Zarp looks for the input box.
const SEARCH_ROWS: usize = 60;

/// Claude Code's input box in a block's output grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ClaudeInputBox {
    /// The `❯` line's displayed row in the output grid.
    pub prompt_row: usize,
    /// The number of lines of the message (the rows between the two rules).
    pub lines: usize,
}

/// The position id under which the `❯` line of `terminal_view_id`'s input box is cached.
pub(crate) fn prompt_row_position_id(terminal_view_id: EntityId) -> String {
    format!("zarp:claude_prompt_row:{terminal_view_id}")
}

/// A row's text. Cells nothing was written to hold `\0`; on Windows, ConPTY leaves the spaces
/// of Claude Code's lines that way (it moves the cursor instead of writing them), so they read
/// as spaces here.
fn row_text(grid: &BlockGrid, row: usize) -> Option<String> {
    let handler = grid.grid_handler();
    let row = handler.row(row)?;
    Some(
        (0..handler.columns())
            .map(|col| match row[col].c {
                '\0' => ' ',
                c => c,
            })
            .collect(),
    )
}

/// A full-width `────` rule (a few cells of slack for a trailing blank). Claude Code writes the
/// session's name near the right end of the top rule once it has one (`──── name ─`).
fn is_rule(text: &str) -> bool {
    let text = text.trim_end();
    let dashes = text.chars().take_while(|c| *c == '─').count();
    dashes >= 20 && text.ends_with('─')
}

/// The input box's first line: `❯ ` and the message, or `>` where Claude Code doubts the
/// terminal's Unicode support (on Windows).
fn is_prompt_line(text: &str) -> bool {
    ["❯", ">"].iter().any(|marker| {
        text.strip_prefix(marker)
            .is_some_and(|rest| rest.starts_with(' ') || rest.is_empty())
    })
}

/// Finds the last input box in `grid`'s output: two rules with a `❯ ` line right under the
/// first. `None` when there is none in the last rows, or when the output is filtered (displayed
/// rows then differ from the grid's).
pub(crate) fn find_claude_input_box(grid: &BlockGrid) -> Option<ClaudeInputBox> {
    if grid.grid_handler().len_displayed().is_some() {
        return None;
    }
    let len = grid.len_displayed();
    let lowest = len.saturating_sub(SEARCH_ROWS);
    let mut bottom_rule = None;
    for row in (lowest..len).rev() {
        let text = row_text(grid, row)?;
        if !is_rule(&text) {
            continue;
        }
        match bottom_rule {
            None => bottom_rule = Some(row),
            Some(bottom) => {
                let prompt_row = row + 1;
                if prompt_row >= bottom {
                    // Two rules in a row: take the upper one as the new bottom.
                    bottom_rule = Some(row);
                    continue;
                }
                let prompt = row_text(grid, prompt_row)?;
                if is_prompt_line(&prompt) {
                    return Some(ClaudeInputBox {
                        prompt_row,
                        lines: bottom - prompt_row,
                    });
                }
                bottom_rule = Some(row);
            }
        }
    }
    None
}

/// The keys that empty Claude Code's input whatever the cursor's place, without interrupting
/// Claude: per line, kill to the line's end (Ctrl+K), to its start (Ctrl+U), then join the next
/// line (Delete) and the previous one (Backspace). Two rounds more than the message's lines.
pub(crate) fn clear_input_bytes(lines: usize) -> Vec<u8> {
    const ROUND: &[u8] = b"\x0b\x15\x1b[3~\x7f";
    ROUND.repeat(lines.max(1) + 2)
}

/// Interrupts Claude Code (its Escape key).
pub(crate) const STOP_BYTES: &[u8] = b"\x1b";

pub(crate) struct IconColors {
    pub fg: ColorU,
    pub hover_fg: ColorU,
    pub bg: ColorU,
    pub hover_bg: ColorU,
    pub border: ColorU,
}

fn icon_button(
    glyph: &'static str,
    action: TerminalAction,
    mouse_state: MouseStateHandle,
    font_family: FamilyId,
    colors: &IconColors,
) -> Box<dyn Element> {
    let (fg, hover_fg, bg, hover_bg, border) = (
        colors.fg,
        colors.hover_fg,
        colors.bg,
        colors.hover_bg,
        colors.border,
    );
    Hoverable::new(mouse_state, move |state| {
        let hovered = state.is_hovered();
        Container::new(
            ConstrainedBox::new(
                Flex::row()
                    .with_main_axis_size(MainAxisSize::Min)
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_child(
                        Text::new_inline(glyph, font_family, 12.)
                            .with_color(if hovered { hover_fg } else { fg })
                            .finish(),
                    )
                    .finish(),
            )
            .finish(),
        )
        .with_uniform_padding(4.)
        .with_padding_left(7.)
        .with_padding_right(7.)
        .with_background_color(if hovered { hover_bg } else { bg })
        .with_border(Border::all(1.).with_border_color(border))
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(8.)))
        .finish()
    })
    .with_cursor(Cursor::PointingHand)
    .on_click(move |ctx, _, _| ctx.dispatch_typed_action(action.clone()))
    .finish()
}

/// The two icons, side by side; the stop only while Claude works.
pub(crate) fn render_icons(
    show_stop: bool,
    trash_state: MouseStateHandle,
    stop_state: MouseStateHandle,
    font_family: FamilyId,
    colors: &IconColors,
) -> Box<dyn Element> {
    let mut row = Flex::row()
        .with_main_axis_size(MainAxisSize::Min)
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_child(icon_button(
            "🗑",
            TerminalAction::ClearClaudeInput,
            trash_state,
            font_family,
            colors,
        ));
    if show_stop {
        row.add_child(
            Container::new(icon_button(
                "■",
                TerminalAction::StopClaude,
                stop_state,
                font_family,
                colors,
            ))
            .with_margin_left(6.)
            .finish(),
        );
    }
    row.finish()
}

#[cfg(test)]
#[path = "claude_input_actions_tests.rs"]
mod tests;
