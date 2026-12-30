#![cfg(test)]

use super::{Tab, assert_done, list_with, the_work_with};
use crate::server::Reply;
use crate::session_on_the_record::{Act, NAME, NOTE};
use crate::terminal::{TestTerminal, told};

const NOTE_ON_WHAT_IS_NEXT: Act = Act {
    values: &["--next", "x"],
    ..NOTE
};

fn assert_asked_after_a_command_and_at_a_start(texts: &str, asked: &str) {
    let list = list_with(&the_work_with(texts), "");
    let tab = Tab::of(
        TestTerminal::new(),
        vec![NOTE.done_with(texts)],
        Reply::of(200, &list),
    );

    assert_done(&mut tab.act(NOTE_ON_WHAT_IS_NEXT));
    assert_done(&mut tab.hook());

    let of_the_work = || told(asked, NAME);
    assert!(
        tab.terminal.told() == [of_the_work(), of_the_work()],
        "{:.300}",
        format!("{texts}: {:?}", tab.terminal.told())
    );
}

#[test]
fn what_the_answer_gives() {
    const WHAT: &str = r#","what":"Move the button""#;
    for (texts, asked) in [
        (format!(r#","request":"Move it"{WHAT}"#), "Move it"),
        (format!(r#","request":null{WHAT}"#), "Move the button"),
        (format!(r#","request":""{WHAT}"#), "Move the button"),
        (WHAT.to_owned(), "Move the button"),
        (String::new(), ""),
        (r#","what":"""#.to_owned(), ""),
    ] {
        assert_asked_after_a_command_and_at_a_start(&texts, asked);
    }
}

#[test]
fn lines_control_characters_and_length() {
    let asked = format!(
        "\nMove \"it\" \\ now\r\u{2028}\u{1b}[2K\0🚪{}",
        "a".repeat(300_000)
    );
    let in_json = serde_json::to_string(&asked).unwrap();

    for field in ["request", "what"] {
        let texts = format!(r#","{field}":{in_json}"#);
        assert_asked_after_a_command_and_at_a_start(&texts, &asked);
    }
}
