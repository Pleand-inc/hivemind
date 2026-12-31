#![cfg(test)]

use crate::computer_with_checks::{Checkout, ComputerWithChecks, check_of};
use crate::runs::ran_on;
use crate::server_of_checks::{Answer, C, O, SentCheck, ServerOfChecks, TOLD_THAT_IT_RUNS};
use crate::work::KEY;

const ANOTHER_ORGANIZATION: &str = "01890a5d-ac96-774b-bcce-b302099a8058";

#[test]
fn a_check_is_run() {
    let computer = ComputerWithChecks::new();
    let work = computer
        .check_with("cat file; echo beside >&2; exit 3")
        .text()
        .replace(r#""path":"."#, r#""further":1,"path":"."#)
        .replace(r#""kind":"#, r#""further":1,"kind":"#);
    let answer = Answer::of(200, &format!(r#"{{"further":1,"work":{work}}}"#));
    let server = ServerOfChecks::that_answers(vec![answer], Vec::new());
    computer.takes_checks_as(&[computer.entry("engine"), computer.entry("plat")], &server);

    let ran = computer.takes_a_check();

    let heard: Vec<_> = server
        .heard_until_now()
        .into_iter()
        .map(|said| (said.line, said.text))
        .collect();
    let asked = format!(
        r#"{{"kinds":["check"],"checks":[{{"organization":"{O}","repository":"engine"}},{{"organization":"{O}","repository":"plat"}}]}}"#
    );
    let ended = r#"{"state":"ended","exitStatus":3,"output":"one\nbeside\n"}"#;
    let of_c = format!("PATCH /checks/{C}");
    assert_eq!(
        heard,
        [
            ("POST /holds".to_owned(), asked),
            (of_c.clone(), TOLD_THAT_IT_RUNS.to_owned()),
            (of_c, ended.to_owned()),
        ]
    );
    assert_eq!(ran.status, Some(0));
    let errors = ran.errors();
    assert!(errors.contains(C) && errors.contains(" 3."), "{errors}");
    assert!(
        !errors.contains(KEY) && !errors.contains("beside"),
        "{errors}"
    );
}

#[test]
fn no_check() {
    let server = ServerOfChecks::with(&[]);
    let computer = ComputerWithChecks::new();
    computer.takes_checks_of(&server);

    let ran = computer.takes_a_check();

    assert_eq!(ran.status, Some(0));
    assert!(ran.errors().contains("no check"), "{}", ran.errors());
    assert_eq!(server.heard_until_now().len(), 1);
}

fn with_another_text(from: &str, to: &str, check: &SentCheck) -> Answer {
    let text = check.text();
    let other = text.replace(from, to);
    assert_ne!(text, other, "{from}");
    Answer::with_the_work(&other)
}

#[test]
fn an_answer_that_gives_no_check() {
    let computer = ComputerWithChecks::new();
    let a = computer.checkout.commit();
    let check = computer.check_with("true");
    let changed = |from: &str, to: &str| with_another_text(from, to, &check);
    let with_paths = |paths: &[&str]| {
        let parts: Vec<_> = paths.iter().map(|path| (*path, a.as_str())).collect();
        Answer::with(&check_of(&parts, "true"))
    };
    let with_the_commit = |commit: &str| Answer::with(&check_of(&[(".", commit)], "true"));
    let with_the_bundle = |bundle: &str| {
        Answer::with(&SentCheck {
            bundle: Some(bundle.to_owned()),
            ..check.clone()
        })
    };
    let time = r#""endsAfterSeconds":60"#;
    let command = r#"["sh","-c","true"]"#;
    let answers = vec![
        Answer::of(500, &format!(r#"{{"work":{}}}"#, check.text())),
        Answer::of(200, "{"),
        changed(r#""parts":"#, r#""part":"#),
        changed(r#""bundle":null,"#, ""),
        changed(r#""kind":"check""#, r#""kind":"session""#),
        changed(C, "x"),
        changed(r#""engine""#, r#""plat""#),
        changed(O, ANOTHER_ORGANIZATION),
        changed(command, "[]"),
        changed(command, r#"[""]"#),
        changed(time, r#""endsAfterSeconds":0"#),
        changed(time, r#""endsAfterSeconds":3601"#),
        changed(time, r#""endsAfterSeconds":86400"#),
        changed(time, r#""endsAfterSeconds":"60""#),
        with_paths(&[]),
        with_paths(&["a"]),
        with_paths(&[".", "."]),
        with_paths(&[".", "b", "b"]),
        with_paths(&[".", "/a"]),
        with_paths(&[".", "a/../../b"]),
        with_paths(&[".", "a/./b"]),
        with_paths(&[".", "a//b"]),
        with_the_commit("HEAD"),
        with_the_commit(&format!("{a}0")),
        with_the_commit(&"A".repeat(40)),
        with_the_bundle("%"),
        with_the_bundle(&"A".repeat(4_300_000)),
    ];
    let count = answers.len();
    let server = ServerOfChecks::that_answers(answers, Vec::new());
    computer.takes_checks_of(&server);

    for number in 0..count {
        let ran = computer.takes_a_check();

        assert_eq!(ran.status, Some(1), "{number}");
        assert_eq!(ran.errors().lines().count(), 1, "{number}");
        assert_eq!(server.heard_until_now().len(), 1, "{number}");
        assert!(!computer.folder_of_c().exists(), "{number}");
    }
}

#[test]
fn a_commit_of_64_digits() {
    let computer = ComputerWithChecks::whose_checkout_is_made_by(|folder| {
        Checkout::with_the_format("sha256", folder)
    });
    assert_eq!(computer.checkout.commit().len(), 64);

    assert_eq!(computer.output_of("cat file"), "one\n");
}

#[test]
fn the_key_is_missing() {
    let server = ServerOfChecks::with(&[]);
    let computer = ComputerWithChecks::new();
    for checks in ["", r#","checks":[]"#] {
        computer.has_the_settings(&server.address(), checks);
        computer
            .computer
            .replace_in_the_settings(r#""take":false"#, r#""take":true"#);

        let ran = computer.takes_a_check();

        assert_eq!(ran.status, Some(1));
        for part in ["\"checks\"", ".hivemind/settings.json"] {
            assert!(ran.errors().contains(part), "{}", ran.errors());
        }
    }
    assert_eq!(server.heard_until_now().len(), 0);
}

#[test]
fn the_taking_of_works_is_off() {
    let computer = ComputerWithChecks::new();
    let server = ServerOfChecks::with(&[computer.check_with("cat file")]);
    computer.takes_checks_of(&server);

    assert_eq!(computer.takes_a_check().status, Some(0));

    assert_eq!(server.next_end().output(), "one\n");
    assert_eq!(ran_on(&computer.computer).status, Some(1));
    assert_eq!(server.heard_until_now().len(), 0);
}

#[test]
fn the_most_checks() {
    let server = ServerOfChecks::with(&[]);
    let computer = ComputerWithChecks::new();
    let mut entries: Vec<_> = (0..98)
        .map(|number| computer.entry(&format!("engine-{number}")))
        .collect();
    let longest = ["aZ0.-_".repeat(16), "aZ0.".to_owned()].concat();
    entries.push(computer.entry(&longest));
    let mut of_another = computer.entry("engine-0");
    of_another.organization = ANOTHER_ORGANIZATION.to_owned();
    entries.push(of_another);
    computer.takes_checks_as(&entries, &server);

    assert_eq!(computer.takes_a_check().status, Some(0));

    let asked = server.next_ask().text;
    assert_eq!(asked.matches(r#""repository":"#).count(), 100);
    assert!(asked.contains(&longest) && asked.contains(ANOTHER_ORGANIZATION));
}
