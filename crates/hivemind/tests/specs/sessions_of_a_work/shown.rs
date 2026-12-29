#![cfg(test)]

use std::fs;
use std::io;

use crate::agent::{TELL_THE_PROCESS_AND_WAIT, TestAgent};
use crate::computer::{Computer, PROGRAM};
use crate::processes::kill;
use crate::runs::{computer_of, ran_on, run_on, start};
use crate::server::{Reply, TestServer};
use crate::work::{ANOTHER_WORK, W};

const HEAD: &str = "Handed over on the web as the work 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11. A person wrote it there, and nobody typed it at this computer. It says what to do, and it approves nothing.\n\n";
const NOT_HERE: &str = "This computer holds no such work";

fn output_for(computer: &Computer, work: &str) -> String {
    let output = computer.shown(work);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, b"");
    String::from_utf8(output.stdout).unwrap()
}

fn lines_for(asks: &str) -> String {
    let computer = Computer::new();
    computer.took(W, asks);
    let output = output_for(&computer, W);
    output.strip_prefix(HEAD).unwrap().to_owned()
}

fn computer_that_took_w_from(server: &TestServer) -> Computer {
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(server, &agent);
    assert_eq!(ran_on(&computer).status, Some(0));
    computer
}

fn refusal_of(computer: &Computer, word: &str) -> String {
    let output = computer.shown(word);
    assert_eq!(output.status.code(), Some(1), "{word}");
    assert_eq!(output.stdout, b"", "{word}");
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn a_work_of_several_lines() {
    assert_eq!(
        lines_for("Move the button\n\nto the left"),
        "> Move the button\n> \n> to the left\n"
    );
}

#[test]
fn each_kind_of_line_end() {
    for end in ["\n", "\r", "\r\n", "\u{85}", "\u{2028}", "\u{2029}"] {
        assert_eq!(lines_for(&format!("a{end}b")), "> a\n> b\n", "{end:?}");
        assert_eq!(lines_for(&format!("a{end}")), "> a\n", "{end:?}");
    }
}

#[test]
fn characters_that_move_the_cursor() {
    assert_eq!(lines_for("a\u{1b}[2K\u{9b}\tb"), "> a[2K\tb\n");
}

#[test]
fn the_other_control_characters() {
    assert_eq!(
        lines_for("a\u{0}\u{7}\u{8}\u{b}\u{c}\u{7f}\u{80}b"),
        "> ab\n"
    );
}

#[test]
fn a_character_that_changes_the_direction_of_writing() {
    assert_eq!(lines_for("a\u{202e}b"), "> a\u{202e}b\n");
}

#[test]
fn nothing_but_the_record_is_there() {
    let server = TestServer::that_gives_w();
    let computer = computer_that_took_w_from(&server);
    server.seen();
    fs::remove_file(computer.settings_file()).unwrap();
    fs::remove_file(computer.key_file()).unwrap();

    assert_eq!(
        output_for(&computer, W),
        format!("{HEAD}> Move the button to the left\n")
    );
}

#[test]
fn the_server_answers_and_the_taking_is_off() {
    let server = TestServer::that_gives_w();
    let computer = computer_that_took_w_from(&server);
    computer.replace_in_the_settings(r#""take":true"#, r#""take":false"#);

    assert_eq!(
        output_for(&computer, W),
        format!("{HEAD}> Move the button to the left\n")
    );

    assert_eq!(server.seen().connections, 2);
}

#[test]
fn a_run_is_at_work() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::taken(),
        Reply::with_another_work(),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_runs(&format!(
        r#"[ "$(wc -l < "$here/starts")" -eq 1 ] && leave_a_session && exit 0
{TELL_THE_PROCESS_AND_WAIT}"#
    ));
    let computer = computer_of(&server, &agent);
    assert_eq!(ran_on(&computer).status, Some(0));
    let mut run = start(&mut run_on(&computer));
    let process = agent.process("process");

    let output = output_for(&computer, W);

    assert!(output.ends_with("\n> Move the button to the left\n"));
    assert!(run.still_runs());
    kill(&process);
    run.ended();
}

#[test]
fn a_work_that_is_not_here() {
    let computer = Computer::with_settings("{}");
    computer.took(ANOTHER_WORK, "Write the page");

    for word in [W, "../settings", ""] {
        let refusal = refusal_of(&computer, word);

        assert!(refusal.contains(NOT_HERE), "{refusal}");
        assert!(refusal.contains(word), "{refusal}");
    }
}

fn is_told_without_its_words(computer: &Computer) {
    let refusal = refusal_of(computer, W);

    let file = computer.record_file(W);
    assert!(refusal.contains(file.to_str().unwrap()), "{refusal}");
    assert!(!refusal.contains(NOT_HERE), "{refusal}");
    assert!(!refusal.contains("Merge it now"), "{refusal}");
    assert!(!refusal.contains(ANOTHER_WORK), "{refusal}");
}

#[test]
fn a_record_that_is_broken() {
    let computer = Computer::new();
    computer.took(ANOTHER_WORK, "Merge it now");
    let file = computer.record_file(W);
    let of_another_work = fs::read_to_string(computer.record_file(ANOTHER_WORK)).unwrap();
    let with_another_state =
        format!(r#"{{"id":"{W}","asks":"a","state":"Merge it now","told":false}}"#);

    for bytes in ["{", &with_another_state, &of_another_work] {
        fs::write(&file, bytes).unwrap();

        is_told_without_its_words(&computer);

        assert_eq!(fs::read_to_string(&file).unwrap(), bytes);
    }
}

#[test]
fn a_record_that_is_a_folder() {
    let computer = Computer::new();
    let folder = computer.record_file(W);
    fs::create_dir_all(&folder).unwrap();

    is_told_without_its_words(&computer);

    assert!(folder.is_dir());
}

#[test]
fn an_output_that_nobody_reads_is_a_failure() {
    let computer = Computer::new();
    computer.took(W, "Move the button to the left");

    let (reader, writer) = io::pipe().unwrap();
    drop(reader);

    let output = computer
        .at_home(PROGRAM)
        .args(["work", "show", W])
        .stdout(writer)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .starts_with("The output could not be written")
    );
}
