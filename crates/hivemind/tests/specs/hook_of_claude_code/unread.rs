#![cfg(test)]

use std::fs;
use std::path::Path;

use crate::computer::{Computer, give};
use crate::hook_of_claude_code::settings_with_the_hook_of;

fn errors_of_a_refused(act: &str, computer: &Computer) -> String {
    let ran = computer.runs_the_hook_command(act);
    let errors = ran.errors();
    assert_eq!(ran.status, Some(1), "{act}: {errors}");
    assert_eq!(ran.output, "", "{act}: {errors}");
    let file = computer.settings_of_claude_code();
    assert!(errors.contains(file.to_str().unwrap()), "{act}: {errors}");
    errors
}

fn files_in(folder: &Path) -> usize {
    fs::read_dir(folder).unwrap().count()
}

#[test]
fn a_file_of_another_form() {
    for (text, wrong) in [
        ("[]", "is no object"),
        ("null", "is no object"),
        (r#"{"hooks":[]}"#, r#""hooks" is no object"#),
        (
            r#"{"hooks":{"SessionStart":{}}}"#,
            r#""SessionStart" is no list"#,
        ),
        (
            r#"{"hooks":{"SessionEnd":{}}}"#,
            r#""SessionEnd" is no list"#,
        ),
        (r#"{"model":"opus",}"#, "is no JSON"),
        (r#"{"model":"opus"} {}"#, "is no JSON"),
        (r#"{"model":"opus","env":{"A":1 2}}"#, "is no JSON"),
        ("", "is no JSON"),
    ] {
        for act in ["add", "remove"] {
            let computer = Computer::with_settings_of_claude_code(text);

            let errors = errors_of_a_refused(act, &computer);

            assert!(errors.contains(wrong), "{act} {text}: {errors}");
            assert!(!errors.contains("opus"), "{act} {text}: {errors}");
            assert_eq!(computer.text_of_the_settings_of_claude_code(), text);
        }
    }
}

#[test]
fn a_file_that_cannot_be_read_or_written() {
    let before = settings_with_the_hook_of("/usr/old/hivemind");
    for act in ["add", "remove"] {
        for (of_the_folder, of_the_file) in [(0o500, 0o600), (0o700, 0o000), (0o700, 0o400)] {
            let computer = Computer::with_settings_of_claude_code(&before);
            let file = computer.settings_of_claude_code();
            let folder = file.parent().unwrap();
            give(&file, of_the_file);
            give(folder, of_the_folder);

            let errors = errors_of_a_refused(act, &computer);

            assert!(errors.contains("Permission denied"), "{act}: {errors}");
            give(folder, 0o700);
            give(&file, 0o600);
            assert_eq!(files_in(folder), 1, "{act}");
            assert_eq!(computer.text_of_the_settings_of_claude_code(), before);
        }
    }
}

#[test]
fn nothing_is_left_beside_a_file_that_was_written() {
    let computer = Computer::new();

    for act in ["add", "remove"] {
        assert_eq!(computer.runs_the_hook_command(act).status, Some(0));

        let file = computer.settings_of_claude_code();
        assert_eq!(files_in(file.parent().unwrap()), 1, "{act}");
    }
}
