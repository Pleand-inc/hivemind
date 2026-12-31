#![cfg(test)]

use std::time::Duration;

use crate::companions::{OpenSession, hook_on};
use crate::hook_of_claude_code::{ATTENDED, assert_done};
use crate::quick_watcher::said_in;
use crate::runs::ran_with;
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{IDLE, ListedSession, R, listed, sign_of};

const OF_CLAUDE_P: &str = "c1d1b8a2-4a55-4b0e-9c3f-0d6b7e2a1f10";
const IN_THE_BACKGROUND: &str = "c2d1b8a2-4a55-4b0e-9c3f-0d6b7e2a1f10";
const IN_THE_CLOUD: &str = "c3d1b8a2-4a55-4b0e-9c3f-0d6b7e2a1f10";
const LONGER_THAN_A_LOOK: Duration = Duration::from_secs(13);

#[test]
fn which_sessions_give_a_sign() {
    let ListedSession { session, .. } = ListedSession::new();
    let sessions = [
        (S, &[][..], &[(ATTENDED, "1")][..]),
        (
            R,
            &["--sdk-url", "https://bridge.example/s/1"],
            &[(ATTENDED, "0")],
        ),
        (OF_CLAUDE_P, &["-p", "Move it"], &[(ATTENDED, "0")]),
        (IN_THE_BACKGROUND, &["--bg"], &[(ATTENDED, "0")]),
        (
            IN_THE_CLOUD,
            &[],
            &[(ATTENDED, "1"), ("CLAUDE_CODE_REMOTE", "true")],
        ),
    ]
    .map(|(id, arguments, variables)| (id, OpenSession::with_the_arguments(arguments), variables));
    session.agent.keeps_as_the_list(
        &sessions
            .each_ref()
            .map(|(id, open, _)| listed("idle", id, &open.process)),
    );

    for (_, open, variables) in &sessions {
        let mut hook = hook_on(&session.computer, &open.process);
        assert_done(&ran_with(hook.envs(variables.iter().copied())));
    }

    let arrivals = session.server.arrivals_within(LONGER_THAN_A_LOOK);
    let mut signs: Vec<_> = said_in(&arrivals)
        .into_iter()
        .filter(|said| said.starts_with("PATCH /sessions/"))
        .collect();
    signs.sort_unstable();
    assert_eq!(signs, [sign_of(R, IDLE), sign_of(S, IDLE)]);
}
