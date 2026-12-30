#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::companions::{Accompanied, OpenSession, hook_on};
use crate::computer::{Computer, PROGRAM};
use crate::hook_of_claude_code::{
    END, START, assert_done, entry_with, hook_of, one_companion_of, settings_with_the_events,
};
use crate::processes::is_running;
use crate::runs::ran_with;
use crate::session::Session;

const LONGER_THAN_A_LOOK: Duration = Duration::from_secs(12);

impl Computer {
    fn keeps_as_the_last_round(&self, text: &str) {
        fs::create_dir_all(self.folder()).unwrap();
        fs::write(self.file_of_the_last_round(), text).unwrap();
    }
}

fn files_under(folder: &Path) -> Vec<(PathBuf, SystemTime, Vec<u8>)> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| {
            if path.is_dir() {
                files_under(&path)
            } else {
                let changed = fs::metadata(&path).unwrap().modified().unwrap();
                let bytes = fs::read(&path).unwrap();
                vec![(path, changed, bytes)]
            }
        })
        .collect()
}

fn second_of_the_last_round(computer: &Computer) -> SystemTime {
    let text = computer.text_of_the_last_round();
    let (_, after) = text.split_once(r#""at":"#).unwrap();
    let millisecond: u64 = after.split_once(',').unwrap().0.parse().unwrap();
    UNIX_EPOCH + Duration::from_secs(millisecond / 1000)
}

pub fn second_named_by(time: &str) -> SystemTime {
    let format = if cfg!(target_os = "macos") {
        ["-j", "-u", "-f", "%Y-%m-%dT%H:%M:%SZ", time, "+%s"].to_vec()
    } else {
        ["-u", "-d", time, "+%s"].to_vec()
    };
    let read = Command::new("date").args(format).output().unwrap();
    let second = String::from_utf8(read.stdout).unwrap();
    UNIX_EPOCH + Duration::from_secs(second.trim().parse().unwrap())
}

#[test]
fn a_computer_that_asks() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    assert_done(&computer.runs_the_hook_command("add"));
    let two = [(); 2].map(|()| {
        let open = OpenSession::new();
        assert_done(&ran_with(&mut hook_on(computer, &open.process)));
        open
    });
    session.next_question();
    computer.waits_for_the_end_of_the_round();
    session.server.arrivals_since_the_last_look();
    let companions = two.each_ref().map(|open| one_companion_of(open, computer));
    for file in [computer.settings_file(), computer.key_file()] {
        fs::remove_file(file).unwrap();
    }
    let files = files_under(computer.home());

    let shown = computer.runs_the_hook_command("show");

    assert_eq!(files_under(computer.home()), files);
    assert_done(&shown);
    let lines: Vec<Vec<_>> = shown
        .output
        .lines()
        .map(|line| line.split('\t').collect())
        .collect();
    let [hook, leaving, count, round, signs, questions] = &lines[..] else {
        panic!("{lines:?}")
    };
    assert_eq!(hook[..], ["hook", PROGRAM]);
    assert_eq!(leaving[..], ["leaving", PROGRAM]);
    assert_eq!(count[..], ["companions", "2"]);
    assert_eq!(signs[..], ["signs", "none"]);
    assert_eq!(questions[..2], ["questions", "unknown"]);
    assert_eq!(questions.len(), 3, "{questions:?}");
    let ["round", time, met] = round[..] else {
        panic!("{round:?}")
    };
    assert_eq!(second_named_by(time), second_of_the_last_round(computer));
    assert_eq!(met, "The server has no work for this computer.");
    thread::sleep(LONGER_THAN_A_LOOK);
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
    assert!(companions.iter().all(|companion| is_running(companion)));
}

#[test]
fn a_computer_without_the_hook() {
    let computer = Computer::new();

    let shown = computer.runs_the_hook_command("show");

    assert_done(&shown);
    let settings = computer.settings_file();
    let questions = format!("questions\tunknown\t{} could not", settings.display());
    let lines =
        format!("hook\tnone\nleaving\tnone\ncompanions\t0\nround\tnone\nsigns\tnone\n{questions}");
    assert!(shown.output.starts_with(&lines), "{}", shown.output);
    assert_eq!(shown.output.lines().count(), 6, "{}", shown.output);
    assert_eq!(fs::read_dir(computer.home()).unwrap().count(), 0);
}

fn first_two_lines_shown_with(settings: &str) -> [String; 2] {
    let computer = Computer::with_settings_of_claude_code(settings);

    let shown = computer.runs_the_hook_command("show");

    assert_done(&shown);
    let mut lines = shown.output.lines().map(str::to_owned);
    [lines.next().unwrap(), lines.next().unwrap()]
}

#[test]
fn the_hook_of_an_earlier_version_is_there() {
    let own = entry_with(&[&hook_of(PROGRAM)]);

    let [hook, leaving] =
        first_two_lines_shown_with(&settings_with_the_events(&[(START, &[&own])]));

    assert_eq!(hook, format!("hook\t{PROGRAM}"));
    let after = leaving.strip_prefix("leaving\tnone\t").unwrap();
    assert!(after.contains("hivemind hook add"), "{leaving}");
}

#[test]
fn two_programs_and_an_end_without_a_start() {
    const OLD: &str = "/usr/old/hivemind";
    let [own, old] = [PROGRAM, OLD].map(|hivemind| entry_with(&[&hook_of(hivemind)]));
    for (settings, of_the_hook) in [
        (
            settings_with_the_events(&[(START, &[&own]), (END, &[&old])]),
            PROGRAM,
        ),
        (settings_with_the_events(&[(END, &[&old])]), "none"),
    ] {
        assert_eq!(
            first_two_lines_shown_with(&settings),
            [format!("hook\t{of_the_hook}"), format!("leaving\t{OLD}")]
        );
    }
}

#[test]
fn settings_that_cannot_be_read() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    let _open = Accompanied::on(computer);
    computer.waits_for_the_end_of_the_round();
    computer.keeps_as_settings_of_claude_code("[]");

    let shown = computer.runs_the_hook_command("show");

    let errors = shown.errors();
    assert_eq!(shown.status, Some(1), "{errors}");
    let file = computer.settings_of_claude_code();
    assert!(errors.contains(file.to_str().unwrap()), "{errors}");
    let lines: Vec<_> = shown.output.lines().collect();
    assert_eq!(lines.len(), 4, "{lines:?}");
    assert_eq!(lines[0], "companions\t1");
    assert!(lines[1].starts_with("round\t2"), "{lines:?}");
    assert_eq!(lines[2], "signs\toff");
    assert!(lines[3].starts_with("questions\t"), "{lines:?}");
}

#[test]
fn whether_the_sessions_of_works_tell_their_questions() {
    for (keys, holds, reason) in [
        (r#","answers":true"#, "answered on the web", vec![]),
        ("", "told", vec![]),
        (
            r#","answers":true,"agent":["claude","--bg","--settings","/srv/s.json"]"#,
            "not told",
            vec![r#""agent""#, r#""--settings""#],
        ),
        (
            r#","answers":true,"agent":["/opt/agent"]"#,
            "not told",
            vec![r#""agent""#, r#""claude""#],
        ),
        (
            r#","answer":true"#,
            "unknown",
            vec!["/.hivemind/settings.json", r#""answer","#],
        ),
    ] {
        let computer = Computer::with_settings(&format!(
            r#"{{"server":"https://work.example","folder":"/"{keys}}}"#
        ));

        let shown = computer.runs_the_hook_command("show");

        assert_done(&shown);
        let line = shown.output.lines().last().unwrap();
        let mut parts = line.split('\t');
        assert_eq!(parts.next(), Some("questions"), "{line}");
        assert_eq!(parts.next(), Some(holds), "{line}");
        let told = parts.next().unwrap_or_default();
        assert_eq!(told.is_empty(), reason.is_empty(), "{line}");
        for part in reason {
            assert!(told.contains(part), "{part}: {line}");
        }
        assert_eq!(parts.next(), None, "{line}");
    }
}

#[test]
fn a_companion_that_was_killed_does_not_count() {
    let session = Session::that_waits_for_a_work();
    let mut open = Accompanied::on(&session.computer);
    session.next_question();
    open.loses_its_companion();

    let shown = session.computer.runs_the_hook_command("show");

    assert!(shown.output.contains("companions\t0\n"), "{}", shown.output);
}

#[test]
fn the_file_on_the_last_round() {
    for (text, line) in [
        (
            r#"{"at":1798515972418,"pause":30,"failed":0,"met":"in /srv/a\tb\nround\t2"}"#,
            "round\t2026-12-29T03:46:12Z\tin /srv/a b round 2",
        ),
        ("{", "round\tnone"),
        (
            r#"{"at":18446744073709551615,"pause":30,"failed":0,"met":""}"#,
            "round\tnone",
        ),
    ] {
        let computer = Computer::new();
        computer.keeps_as_the_last_round(text);

        let shown = computer.runs_the_hook_command("show");

        assert_done(&shown);
        assert_eq!(shown.output.lines().nth(3), Some(line), "{text}");
        assert_eq!(shown.output.lines().count(), 6, "{text}");
    }
}
