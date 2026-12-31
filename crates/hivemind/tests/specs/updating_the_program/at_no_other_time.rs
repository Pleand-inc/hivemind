#![cfg(test)]

use std::fs;
use std::process::Command;
use std::time::SystemTime;

use crate::companions::{OpenSession, hook_of};
use crate::computer::text_of;
use crate::hook_of_claude_code::one_companion_of;
use crate::installing_the_program::names_in;
use crate::repository::root;
use crate::session::Session;
use crate::updating_the_program::{FIRST, NEWEST, Updating};

#[test]
fn the_other_commands_while_a_newer_release_is_there() {
    let Session {
        server,
        agent,
        computer,
    } = Session::that_waits_for_a_work();
    let updating = Updating::on_a_computer_after(computer, &[FIRST]);
    let session = Session {
        server,
        agent,
        computer: updating.computer,
    };
    let computer = &session.computer;
    let origin = &updating.origin;
    let open = OpenSession::new();
    let mut hook = hook_of(&computer.place(), computer, &open.process);
    hook.env("PATH", origin.path_for(computer));

    let mut outputs = vec![text_of(&hook.output().unwrap())];
    session.next_question();
    computer.waits_for_the_end_of_the_round();
    computer.holds_a_round_that_ended_at(SystemTime::UNIX_EPOCH, 0);
    session.next_question();
    one_companion_of(&open, computer);
    for words in [["hook", "show"], ["work", "list"], ["session", "list"]] {
        let mut command = Command::new(computer.place());
        command.args(words);
        let output = origin.is_reached_by(computer, command).output().unwrap();
        outputs.push(text_of(&output));
    }

    assert_eq!(origin.asked(), "");
    for output in outputs {
        for part in [NEWEST, "hivemind update"] {
            assert!(!output.contains(part), "{output}");
        }
    }
    assert_eq!(computer.version_at_the_place(), "hivemind 0.5.0\n");
}

#[test]
fn which_part_of_the_program_knows_the_releases() {
    let folder = root().join("crates/hivemind/src");
    let files_with = |part: &str| {
        let mut names = names_in(&folder);
        names.retain(|name| {
            fs::read_to_string(folder.join(name))
                .unwrap()
                .contains(part)
        });
        names
    };

    for part in ["github.com", "/releases", "install.sh", "\"curl\""] {
        assert_eq!(files_with(part), ["update.rs"], "{part}");
    }
    assert_eq!(files_with("update::to"), ["main.rs"]);
    let main = fs::read_to_string(folder.join("main.rs")).unwrap();
    assert_eq!(main.matches("update::to").count(), 1);
    let (before, _) = main.split_once("update::to").unwrap();
    let arm = before.rsplit("Command::").next().unwrap();
    assert!(arm.starts_with("Update(version) =>"), "{arm}");
}
