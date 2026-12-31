#![cfg(test)]

use crate::computer_that_sends::{ComputerThatSends, ended_with, refusal, running_on, taken};

fn holds_a_command_for_a_terminal(text: &str) -> bool {
    text.chars()
        .any(|character| character.is_control() && !['\t', '\n'].contains(&character))
}

#[test]
fn an_output_with_commands_for_a_terminal() {
    let output = "\u{1b}]0;title\u{7}one\r\ttwo\n\u{1b}]52;c;Y2xpcA==\u{7}\u{9b}31mthree\u{7f}\n";

    let ran = ComputerThatSends::new().ran_with(vec![
        taken(),
        running_on("stu\u{1b}[2Jdio\nof another"),
        ended_with("0", output),
    ]);

    assert_eq!(ran.output, "]0;titleone\ttwo\n]52;c;Y2xpcA==31mthree\n");
    let errors = ran.errors();
    assert!(!holds_a_command_for_a_terminal(&errors));
    assert_eq!(
        errors.lines().next(),
        Some("The check runs on stu[2Jdio of another.")
    );
}

#[test]
fn a_code_of_the_server_with_a_command_for_a_terminal() {
    let ran =
        ComputerThatSends::new().ran_with(vec![refusal(409, r#""code":"no\u001b[2J\nform""#)]);

    let errors = ran.errors();
    assert_eq!(ran.status, Some(75));
    assert!(errors.ends_with("with the word no[2J form.\n"), "{errors}");
    assert_eq!(errors.lines().count(), 1);
}
