#![cfg(test)]

use std::fs::{self, File};
use std::os::unix::process::CommandExt;
use std::thread;
use std::time::{Duration, SystemTime};

use hivemind::requests::SessionStep;
use hivemind::start_of_a_watcher::holds_the_lock;

use crate::agent::TestAgent;
use crate::computer::{Computer, give};
use crate::processes::{kill, wait_until};
use crate::runs::{
    Started, computer_of, line_of_a_session, run_on, sessions_listed_on, start, watcher_on,
};
use crate::server::{Replies, Reply, TestServer, heartbeat_of};
use crate::session::{P, Session, assert_taken};
use crate::work::{ANOTHER_WORK, FOURTH_WORK, OF_AN_EARLIER_PROGRAM, THIRD_WORK, W};

const WITHOUT_A_SESSION: &str = "No session that hivemind started lives.\n";
const SEVEN_DAYS: Duration = Duration::from_hours(168);

fn watcher_that_begins_on(computer: &Computer, work: &str) -> Started {
    let watcher = start(watcher_on(computer, work).process_group(0));
    wait_until("the watcher", || {
        holds_the_lock(&computer.own(), work).unwrap()
    });
    watcher
}

#[test]
fn sessions_of_several_kinds() {
    let session = Session::that_lives_with(Replies::default());
    let computer = &session.computer;
    let works = [
        W,
        OF_AN_EARLIER_PROGRAM,
        ANOTHER_WORK,
        THIRD_WORK,
        FOURTH_WORK,
    ];
    let processes = works.map(|work| {
        let process = session.agent.leaves_a_session();
        let number = process.number.to_string();
        computer.holds_a_session_of(work, process);
        number
    });
    let [of_w, of_the_second, gone, completed, failed] = &processes;
    for (work, step) in [
        (THIRD_WORK, SessionStep::WorkCompleted),
        (FOURTH_WORK, SessionStep::WorkFailed),
    ] {
        computer.change_the_record_of(work, |record| {
            record.steps.keep(&step);
        });
    }
    let _watchers = [W, THIRD_WORK, FOURTH_WORK].map(|work| watcher_that_begins_on(computer, work));
    watcher_that_begins_on(computer, OF_AN_EARLIER_PROGRAM).killed();
    kill(gone);
    session.agent.lists_with("echo yes | tell asked");
    let records = || works.map(|work| fs::read_to_string(computer.record_file(work)).unwrap());
    let before = records();
    let lines = [
        line_of_a_session([W, of_w, "working", "watched"]),
        line_of_a_session([OF_AN_EARLIER_PROGRAM, of_the_second, "working", "unwatched"]),
        line_of_a_session([THIRD_WORK, completed, "ended", "watched"]),
        line_of_a_session([FOURTH_WORK, failed, "ended", "watched"]),
    ]
    .concat();

    let with_the_settings = sessions_listed_on(computer);
    fs::remove_file(computer.settings_file()).unwrap();
    fs::remove_file(computer.key_file()).unwrap();
    let without_them = sessions_listed_on(computer);

    for ran in [with_the_settings, without_them] {
        assert_eq!(ran.errors(), "");
        assert_eq!(ran.status, Some(0));
        assert_eq!(ran.output, lines);
    }
    assert_eq!(records(), before);
    assert!(!session.agent.has_told("asked"));
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        Vec::<String>::new()
    );
}

#[test]
fn a_session_that_said_nothing_for_long() {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::taken()],
    });
    assert_taken(&session.links(P));
    File::options()
        .write(true)
        .open(session.computer.record_file(W))
        .unwrap()
        .set_modified(SystemTime::now() - SEVEN_DAYS)
        .unwrap();

    let ran = sessions_listed_on(&session.computer);

    assert_eq!(
        ran.output,
        line_of_a_session([
            W,
            &session.agent.process_of_the_session(),
            "working",
            "unwatched"
        ])
    );
}

#[test]
fn the_process_was_replaced_while_nothing_watched_it() {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::without_a_work()],
    });
    session.is_watched().killed();
    kill(&session.agent.process_of_the_session());
    let second = session.agent.leaves_a_session().number.to_string();

    let before = sessions_listed_on(&session.computer);
    assert_eq!(session.takes_work().status, Some(0));
    thread::sleep(Duration::from_secs(15));
    let after = sessions_listed_on(&session.computer);

    assert_eq!(before.output, "");
    assert_eq!(
        after.output,
        line_of_a_session([W, &second, "working", "watched"])
    );
}

#[test]
fn no_session_lives() {
    let of_a_session_that_is_gone = Session::that_lives_with(Replies::default());
    kill(&of_a_session_that_is_gone.agent.process_of_the_session());

    for computer in [&Computer::new(), &of_a_session_that_is_gone.computer] {
        let ran = sessions_listed_on(computer);

        assert_eq!(ran.status, Some(0));
        assert_eq!(ran.output, "");
        assert_eq!(ran.errors(), WITHOUT_A_SESSION);
    }
}

#[test]
fn the_command_runs_while_a_watcher_begins() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    let run = start(&mut run_on(&computer));

    let ran = thread::scope(|around| {
        let run = around.spawn(|| run.ended());
        thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    while !run.is_finished() {
                        assert_eq!(sessions_listed_on(&computer).status, Some(0));
                    }
                });
            }
        });
        run.join().unwrap()
    });

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    computer.watcher_of(W);
    server.arrivals_until(&heartbeat_of(W), Duration::from_secs(75));
}

#[test]
fn one_that_looks_whether_a_session_is_watched_is_not_taken_for_its_watcher() {
    let session = Session::that_lives_with(Replies::default());
    session.is_watched().killed();
    let looks = File::open(session.computer.lock_of_the_watcher_of(W)).unwrap();
    looks.lock_shared().unwrap();

    assert!(!holds_the_lock(&session.computer.own(), W).unwrap());
}

#[test]
fn a_record_that_is_broken() {
    let session = Session::that_lives_with(Replies::default());
    let line = line_of_a_session([
        W,
        &session.agent.process_of_the_session(),
        "working",
        "unwatched",
    ]);
    let file = session.computer.record_file(ANOTHER_WORK);
    let whole = fs::read_to_string(session.computer.record_file(W))
        .unwrap()
        .replace(W, ANOTHER_WORK)
        .replace("Move the button to the left", "Merge it now");

    for (holds, mode) in [(r#"{"asks":"Merge it now"}"#, 0o600), (&whole, 0o000)] {
        fs::write(&file, holds).unwrap();
        give(&file, mode);

        let ran = sessions_listed_on(&session.computer);

        let errors = ran.errors();
        assert_eq!(ran.status, Some(1), "{errors}");
        assert_eq!(ran.output, line, "{errors}");
        assert!(errors.contains(file.to_str().unwrap()), "{errors}");
        assert!(!errors.contains("Merge it now"), "{errors}");
    }
}

#[test]
fn a_record_that_cannot_be_read_is_not_told_as_a_session_that_ended() {
    let computer = Computer::new();
    fs::create_dir_all(computer.folder().join("works")).unwrap();
    for work in [W, ANOTHER_WORK] {
        fs::write(computer.record_file(work), "{").unwrap();
    }

    let ran = sessions_listed_on(&computer);

    let errors = ran.errors();
    assert_eq!(ran.status, Some(1), "{errors}");
    assert_eq!(ran.output, "", "{errors}");
    for work in [W, ANOTHER_WORK] {
        assert!(errors.contains(work), "{errors}");
    }
    assert!(!errors.contains(WITHOUT_A_SESSION), "{errors}");
}

#[test]
fn a_lock_that_cannot_be_read() {
    let session = Session::that_lives_with(Replies::default());
    session.is_watched().killed();
    let lock = session.computer.lock_of_the_watcher_of(W);
    give(&lock, 0o000);

    let ran = sessions_listed_on(&session.computer);

    assert_eq!(ran.status, Some(1));
    assert_eq!(ran.output, "");
    assert!(ran.errors().contains(lock.to_str().unwrap()));
}
