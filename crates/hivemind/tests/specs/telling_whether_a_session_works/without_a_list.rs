#![cfg(test)]

use std::fs;
use std::thread;
use std::time::Duration;

use crate::agent::PRINT_THE_LIST_THAT_IS_KEPT;
use crate::processes::is_running;
use crate::quick_watcher::{said_in, seconds};
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{IDLE, ListedSession, listed_with, sign_of, within};

const LONGEST_LIST: Duration = Duration::from_secs(10);
const RUNS_ON_WITH_A_SECOND_PROGRAM: &str = r#"
sleep 60 &
echo "$!" | tell second
echo $$ | tell first
wait"#;

enum Fault {
    IsNotThere,
    Does(&'static str),
    NamesTheProcessAlone,
}

fn assert_that_nothing_is_told_with(fault: &Fault, longest: Duration) {
    let listed = ListedSession::new();
    let agent = &listed.session.agent;
    match fault {
        Fault::IsNotThere => fs::remove_file(agent.program_of_the_list()).unwrap(),
        Fault::Does(script) => agent.lists_with(script),
        Fault::NamesTheProcessAlone => {
            let whole = listed_with(r#","status":"idle""#, S, &listed.open.process);
            agent.keeps_as_the_list(&[whole.replace(r#""sessionId""#, r#""session""#)]);
        }
    }
    let mut signs = listed.gets_a_quick_companion();
    let companion = signs.open.companion();
    let server = &signs.session.server;

    let meanwhile = server.arrivals_within(seconds(60));
    signs.is_listed_with("idle");
    signs.session.agent.lists_with(PRINT_THE_LIST_THAT_IS_KEPT);

    assert_eq!(said_in(&meanwhile), [""; 0]);
    let arrivals = server.arrivals_until(&sign_of(S, IDLE), longest);
    assert_eq!(arrivals.len(), 1);
    assert!(signs.open.has_its_companion());
    assert_eq!(signs.open.companion(), companion);
}

#[test]
fn each_fault_of_the_list() {
    thread::scope(|scope| {
        for fault in [
            Fault::IsNotThere,
            Fault::Does("exit 1"),
            Fault::Does("printf '{'"),
            Fault::Does("printf '[]'"),
            Fault::NamesTheProcessAlone,
        ] {
            scope.spawn(move || assert_that_nothing_is_told_with(&fault, within(22)));
        }
        scope.spawn(|| {
            assert_that_nothing_is_told_with(
                &Fault::Does(RUNS_ON_WITH_A_SECOND_PROGRAM),
                within(22) + LONGEST_LIST,
            );
        });
    });
}

#[test]
fn a_session_that_gave_a_sign_before_the_fault() {
    for script in ["exit 1", "printf '[]'"] {
        let mut signs = ListedSession::new().timed();
        assert_eq!(signs.says_at(0), [sign_of(S, IDLE)]);

        signs.session.agent.lists_with(script);

        assert_eq!(signs.says_from_to(10, 400), [], "{script}");
    }
}

#[test]
fn a_program_that_runs_on_is_ended_with_what_it_started() {
    let mut signs = ListedSession::new().timed();
    signs
        .session
        .agent
        .lists_with(RUNS_ON_WITH_A_SECOND_PROGRAM);

    assert_eq!(signs.says_at(0), [""; 0]);

    for program in ["first", "second"] {
        assert!(!is_running(&signs.session.agent.process(program)));
    }
}
