use super::*;

#[test]
fn rules_are_full_width_dashes() {
    assert!(is_rule(&"─".repeat(80)));
    assert!(is_rule(&format!("{}  ", "─".repeat(80))));
    assert!(!is_rule("❯ ligne un"));
    assert!(!is_rule(&format!("── Title {}", "─".repeat(60))));
    assert!(is_rule(&format!(
        "{} État d'avancement du projet ─",
        "─".repeat(60)
    )));
    assert!(!is_rule(&format!("{} texte", "─".repeat(60))));
    assert!(!is_rule("───"));
    assert!(!is_rule(""));
}

#[test]
fn prompt_lines_start_with_either_marker() {
    assert!(is_prompt_line("❯ ligne un"));
    assert!(is_prompt_line("> ligne un"));
    assert!(is_prompt_line(">"));
    assert!(is_prompt_line("❯     "));
    assert!(!is_prompt_line(">> ligne"));
    assert!(!is_prompt_line(" > ligne"));
    assert!(!is_prompt_line("ligne"));
}

#[test]
fn clearing_takes_two_rounds_more_than_the_lines() {
    let round = b"\x0b\x15\x1b[3~\x7f".len();
    assert_eq!(clear_input_bytes(1).len(), 3 * round);
    assert_eq!(clear_input_bytes(3).len(), 5 * round);
    // An empty count still clears the one line there is.
    assert_eq!(clear_input_bytes(0).len(), 3 * round);
    assert!(clear_input_bytes(2).starts_with(b"\x0b\x15\x1b[3~\x7f"));
}
