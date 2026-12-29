#![cfg(test)]

use std::fs;
use std::os::unix::process::CommandExt;
use std::process::{self, Command};
use std::thread;
use std::time::{Duration, Instant};

use hivemind::moment::Moment;
use hivemind::process::Process;
use hivemind::watch::{Act, Watch};

use crate::agent::LIST_THE_SESSIONS;
use crate::processes::{is_running, kill, wait_until};
use crate::quick_watcher::{heartbeats_in, said_in, seconds, watching};
use crate::runs::{line_of_a_session, sessions_listed_on, watcher_on};
use crate::server::{Replies, Reply, heartbeat_of, told_the_end_of_the_session_of};
use crate::session::{P, Session, assert_taken};
use crate::work::W;

const RUN_FOR_60_SECONDS: &str = r#"sleep 60 &
echo "$$ $!" >> "$here/of-the-list"
wait"#;

fn session_whose_end_is_taken() -> Session {
    Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::taken()],
    })
}

fn list_that_gives_none_when_it_is_asked_for_time(times: &str) -> String {
    format!(
        r#"
asked=$(($(cat "$here/asked" 2> /dev/null || echo 0) + 1))
echo "$asked" | tell asked
case $asked in {times}) printf '[]'; exit 0;; esac
{LIST_THE_SESSIONS}"#
    )
}

fn wait_until_the_record_holds(session: &Session, process: &Process) {
    wait_until("the new process in the record", || {
        session.computer.record_of(W).session.unwrap().process == *process
    });
}

#[test]
fn the_process_is_replaced() {
    let session = session_whose_end_is_taken();
    let _watcher = session.is_watched();
    kill(&session.agent.process_of_the_session());
    thread::sleep(seconds(15));

    let second = session.agent.leaves_a_session();

    let arrivals = session.server.arrivals_within(seconds(130));
    assert!(arrivals.len() >= 2, "{arrivals:#?}");
    assert_eq!(heartbeats_in(&arrivals).len(), arrivals.len());
    wait_until_the_record_holds(&session, &second);
    let second = second.number.to_string();
    assert_eq!(
        sessions_listed_on(&session.computer).output,
        line_of_a_session([W, &second, "working", "watched"])
    );
    kill(&second);
    let end = told_the_end_of_the_session_of(W);
    session.server.arrivals_until(&end, seconds(40));
}

#[test]
fn one_look_finds_the_process_again() {
    let session = session_whose_end_is_taken();
    session
        .agent
        .lists_with(&list_that_gives_none_when_it_is_asked_for_time("1|2|4|5"));
    let first = session.agent.process_of_the_session();
    let second = session.agent.leaves_a_session();
    let _watcher = session.is_watched();

    kill(&first);
    wait_until_the_record_holds(&session, &second);
    let third = session.agent.leaves_a_session();
    kill(&second.number.to_string());
    wait_until_the_record_holds(&session, &third);

    session.server.arrivals_until(&heartbeat_of(W), seconds(75));
    assert_eq!(session.agent.told("asked"), "6\n");
    let arrivals = session.server.arrivals_within(seconds(40));
    assert_eq!(heartbeats_in(&arrivals).len(), arrivals.len());
}

#[test]
fn a_new_process_that_could_not_be_written_down_is_written_down_later() {
    let session = session_whose_end_is_taken();
    let _watcher = session.is_watched();
    let folder = session.computer.cannot_write_the_record_of(W);
    kill(&session.agent.process_of_the_session());
    let second = session.agent.leaves_a_session();
    thread::sleep(seconds(30));

    fs::remove_dir(folder).unwrap();

    wait_until_the_record_holds(&session, &second);
}

#[test]
fn the_process_is_replaced_while_a_command_is_at_work() {
    let held_back = Duration::from_secs(5);
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::taken_after(held_back)],
    });
    let _watcher = session.is_watched();
    let command = session.starts(&["link", W, P]);
    session.server.next_arrival();

    kill(&session.agent.process_of_the_session());
    let second = session.agent.leaves_a_session();

    assert_taken(&command.ended());
    wait_until_the_record_holds(&session, &second);
    let record = session.computer.record_of(W);
    assert_eq!(record.first_step_that_waits(), None);
}

#[test]
fn a_process_that_comes_after_the_end_was_told_is_not_followed() {
    let now = Moment::now();
    let this_process = Process::with_the_number(process::id()).unwrap();
    let gone = Process {
        began: this_process.began - 1,
        ..this_process.clone()
    };
    let mut watch = Watch::begun_at(now, gone);

    let acts = [None, None, None, Some(this_process)].map(|replaced| {
        watch.look(|| replaced);
        watch.act_at(now, || true)
    });

    assert_eq!(
        acts,
        [Act::Wait, Act::Wait, Act::TellTheEnd, Act::TellTheEnd]
    );
}

#[test]
fn the_list_still_names_the_process_that_ended() {
    let session = session_whose_end_is_taken();
    let mut watcher = session.is_watched();
    let process = session.agent.process_of_the_session();

    kill(&process);

    let end = told_the_end_of_the_session_of(W);
    let arrivals = session.server.arrivals_until(&end, seconds(40));
    assert_eq!(said_in(&arrivals), [end]);
    assert!(watcher.still_runs());
    assert_eq!(session.agent.process_of_the_session(), process);
}

#[test]
fn a_process_that_nobody_collected() {
    let session = session_whose_end_is_taken();
    session.agent.lists_with("printf '[]'");
    let mut not_collected = Command::new("sleep").arg("300").spawn().unwrap();
    let process = Process::with_the_number(not_collected.id()).unwrap();
    session.computer.holds_a_session_of(W, process);
    let _watcher = session.is_watched();

    not_collected.kill().unwrap();

    let end = told_the_end_of_the_session_of(W);
    let arrivals = session.server.arrivals_until(&end, seconds(40));
    assert_eq!(said_in(&arrivals), [end]);
    not_collected.wait().unwrap();
}

#[test]
fn the_list_cannot_be_read() {
    thread::scope(|scope| {
        for script in ["rm \"$0\"", "printf '{'", RUN_FOR_60_SECONDS] {
            scope.spawn(move || {
                let session = session_whose_end_is_taken();
                session.agent.lists_with(script);
                let _watcher = watching(
                    &session.computer,
                    watcher_on(&session.computer, W).process_group(0),
                );

                kill(&session.agent.process_of_the_session());
                let killed = Instant::now();

                let end = told_the_end_of_the_session_of(W);
                let arrivals = session.server.arrivals_until(&end, Duration::from_secs(70));
                assert_eq!(said_in(&arrivals), [end], "{script}");
                assert!(killed.elapsed() > Duration::from_secs(20), "{script}");
                let of_the_list = fs::read_to_string(session.agent.folder().join("of-the-list"))
                    .unwrap_or_default();
                assert_eq!(
                    of_the_list.split_whitespace().count(),
                    if script == RUN_FOR_60_SECONDS { 6 } else { 0 }
                );
                for process in of_the_list.split_whitespace() {
                    assert!(!is_running(process), "{process}");
                }
            });
        }
    });
}
