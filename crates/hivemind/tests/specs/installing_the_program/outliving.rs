#![cfg(test)]

use std::fs;
use std::os::unix::fs::symlink;
use std::time::SystemTime;

use crate::companions::{OpenSession, hook_of};
use crate::hook_of_claude_code::one_companion_of;
use crate::installing_the_program::{NOTICES, Origin};
use crate::processes::{LONGEST_WAIT, wait_until};
use crate::runs::{HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT, copy_of_hivemind_in, ran_with};
use crate::server::{Reply, told_a_session_of};
use crate::session::Session;
use crate::work::W;

const FIRST: &str = "0.5.0";

fn program_that_tells_its_runs(version: &str, origin: &Origin) -> String {
    format!(
        "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'hivemind {version}'; exit; fi\necho \"{version} $*\" >> '{}'\n{HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT}",
        origin.path("runs").display()
    )
}

#[test]
fn a_companion_of_a_version_that_was_deleted() {
    let origin = Origin::new();
    for version in ["0.6.0", "0.7.0"] {
        origin.releases(version, &program_that_tells_its_runs(version, &origin));
    }
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    let folder = computer.folder_of(FIRST);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(NOTICES), "the notices").unwrap();
    fs::create_dir(computer.folder_of_the_place()).unwrap();
    symlink(copy_of_hivemind_in(&folder), computer.place()).unwrap();
    let open = OpenSession::new();
    let hook = ran_with(&mut hook_of(&computer.place(), computer, &open.process));
    assert_eq!(hook.status, Some(0), "{}{}", hook.output, hook.errors());
    session.next_question();
    computer.waits_for_the_end_of_the_round();
    let companion = one_companion_of(&open, computer);

    origin.installs("0.6.0", computer);
    origin.installs("0.7.0", computer);
    assert!(!folder.exists());
    session.server.gets(Reply::with_w());
    computer.holds_a_round_that_ended_at(SystemTime::UNIX_EPOCH, 0);

    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
    assert_eq!(one_companion_of(&open, computer), companion);
    assert_eq!(session.agent.works_started(), [W]);
    let runs = origin.path("runs");
    wait_until("the watcher of the newest version", || {
        fs::read_to_string(&runs)
            .is_ok_and(|runs| runs.contains(&format!("0.7.0 session watch {W}")))
    });
}
