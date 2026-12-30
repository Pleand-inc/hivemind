#![cfg(test)]

use std::thread;
use std::time::{Duration, Instant};

use crate::agent::LIST_THE_SESSIONS;
use crate::companions::companion_on;
use crate::processes::{LONGEST_WAIT, wait_until};
use crate::quick_watcher::{said_beside_heartbeats_in, said_in, seconds};
use crate::server::{ASKED_FOR_A_WORK, Reply, told_a_session_of};
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{
    ASKING, IDLE, ListedSession, SessionWithSigns, WORKING, sign_of, within,
};
use crate::work::W;

const SECONDS_OF_A_LOOK: u64 = 2;
const TAKES_8_SECONDS_OF_THE_COMPANION: &str = "echo 1 | tell began\nsleep 1.6";

#[test]
fn a_session_is_opened() {
    thread::scope(|scope| {
        for (listed_after, longest) in [(0, 5), (5, 17)] {
            scope.spawn(move || {
                let listed = ListedSession::new();
                if listed_after > 0 {
                    listed.session.agent.keeps_as_the_list(&[]);
                }
                let mut companion = companion_on(&listed.session.computer, &listed.open.process);
                let ListedSession { session, open } = listed;
                let process = open.process.clone();

                let began = Instant::now();
                let _open = open.accompanied_by(&mut companion);
                thread::sleep(Duration::from_secs(listed_after));
                session.lists_s_with("idle", &process);

                let first = session.server.next();
                assert_eq!(first.said, sign_of(S, IDLE));
                let gone = first.at - began;
                assert!(gone >= Duration::from_secs(listed_after), "{gone:?}");
                assert!(gone < Duration::from_secs(longest), "{gone:?}");
            });
        }
    });
}

#[test]
fn a_turn_begins_asks_and_ends() {
    let signs = ListedSession::new().gets_a_quick_companion();
    let server = &signs.session.server;
    assert_eq!(server.next_arrival(), sign_of(S, IDLE));

    for (status, body) in [
        ("busy", WORKING),
        ("waiting", ASKING),
        ("busy", WORKING),
        ("idle", IDLE),
    ] {
        signs.is_listed_with(status);
        let changed = Instant::now();

        let arrivals = server.arrivals_within(seconds(30));

        assert_eq!(said_in(&arrivals), [sign_of(S, body)]);
        let gone = arrivals[0].at - changed;
        assert!(gone < within(17), "{gone:?}");
    }
}

#[test]
fn nothing_changes() {
    let mut signs = ListedSession::new().timed();
    signs.is_listed_with("busy");
    assert_eq!(signs.says_at(0), [sign_of(S, WORKING)]);

    assert_eq!(signs.says_from_to(10, 200), []);
}

fn wait_for_a_further_look_at(signs: &SessionWithSigns) {
    let agent = &signs.session.agent;
    let before = agent.starts_of_the_list();
    wait_until("a further look", || agent.starts_of_the_list() > before);
    thread::sleep(seconds(SECONDS_OF_A_LOOK));
}

#[test]
fn a_state_between_two_looks() {
    let signs = ListedSession::new().gets_a_quick_companion();
    assert_eq!(signs.session.server.next_arrival(), sign_of(S, IDLE));
    wait_for_a_further_look_at(&signs);

    signs.is_listed_with("busy");
    thread::sleep(seconds(4));
    signs.is_listed_with("idle");

    wait_for_a_further_look_at(&signs);
    wait_for_a_further_look_at(&signs);
    assert_eq!(signs.session.server.arrivals_since_the_last_look(), [""; 0]);
}

fn session_whose_list_names_those_of_works_too() -> ListedSession {
    let listed = ListedSession::new();
    let agent = &listed.session.agent;
    agent.starts_sessions_with(&format!(
        "{TAKES_8_SECONDS_OF_THE_COMPANION}\nleave_a_session"
    ));
    agent.lists_with(&format!(
        r#"printf x >> "$here/starts-of-the-list"
sed 's/]$//' "$here/listed"
({LIST_THE_SESSIONS}) | sed -e 's/^\[]$/]/' -e 's/^\[/,/'"#
    ));
    listed
        .session
        .computer
        .replace_in_the_settings(r#""take":false"#, r#""take":true"#);
    listed
}

#[test]
fn a_round_is_due_at_the_same_look() {
    for changes_while_the_agent_runs in [false, true] {
        let signs = session_whose_list_names_those_of_works_too().gets_a_quick_companion();
        let server = &signs.session.server;
        server.arrivals_until(&sign_of(S, IDLE), LONGEST_WAIT);
        for _ in 0..2 {
            wait_for_a_further_look_at(&signs);
        }

        server.gets(Reply::with_w());
        if changes_while_the_agent_runs {
            signs.session.agent.told("began");
        }
        signs.is_listed_with("busy");

        let step = told_a_session_of(W);
        let sign = sign_of(S, WORKING);
        let arrivals = server.arrivals_until(&sign, LONGEST_WAIT);
        assert_eq!(
            said_beside_heartbeats_in(&arrivals),
            [ASKED_FOR_A_WORK, &step, &sign],
            "{changes_while_the_agent_runs}"
        );
        let started = arrivals.iter().find(|arrival| arrival.said == step);
        let gone = arrivals.last().unwrap().at - started.unwrap().at;
        assert!(gone < within(5), "{gone:?}");
    }
}
