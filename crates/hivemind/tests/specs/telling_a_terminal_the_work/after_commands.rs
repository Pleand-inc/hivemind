#![cfg(test)]

use super::{MOVE_IT, OIL_IT, OIL_THE_LIFT, Tab, assert_done, told_move_it};
use crate::server::Reply;
use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, NAME, NOTE, RELEASE, RELEASE_WITH_NEXT, REQUEST, S, START, TICK, UNTICK,
    both_done_with, given_back, patched, path_of, path_of_the_holder,
};
use crate::terminal::{told, told_no_work};

const THE_PART_IS_DONE: &str = r#","request":"Move it","parts":[{"text":"Left","done":true}]"#;
const THE_PART_IS_NOT_DONE: &str = r#","request":"Move it","parts":[{"text":"Left","done":false}]"#;
const NOTE_ON_THE_LIFT: [&str; 4] = ["note", OIL_THE_LIFT, "--waits", "oil"];

fn done_on_the_lift() -> Reply {
    Reply::of(
        200,
        &NOTE
            .answer_with(OIL_IT)
            .replace("move-the-button", OIL_THE_LIFT),
    )
}

#[test]
fn each_of_the_six_commands() {
    let acts = [
        (
            Act {
                values: &["--what", "Move the button"],
                ..START
            },
            MOVE_IT,
        ),
        (CLAIM, MOVE_IT),
        (
            Act {
                values: &["--request", "Move it"],
                request: "",
                ..REQUEST
            },
            MOVE_IT,
        ),
        (
            Act {
                values: &["1"],
                request: "",
                ..TICK
            },
            THE_PART_IS_DONE,
        ),
        (
            Act {
                values: &["1"],
                request: "",
                ..UNTICK
            },
            THE_PART_IS_NOT_DONE,
        ),
        (
            Act {
                values: &["--next", "Look at the phone"],
                ..NOTE
            },
            MOVE_IT,
        ),
    ];
    let tab = Tab::answered_with(acts.map(|(act, texts)| act.done_with(texts)).to_vec());

    let sent = [
        format!("PUT {} ", path_of("")),
        format!("PUT {} ", path_of_the_holder(S)),
        format!("PATCH {} ", path_of("")),
        format!("PATCH {} ", path_of("/parts/1")),
        format!("PATCH {} ", path_of("/parts/1")),
        format!("PATCH {} ", path_of("")),
    ];
    for (count, ((act, _), sent)) in (1..).zip(acts.into_iter().zip(sent)) {
        assert_done(&mut tab.act(act));

        let told = tab.terminal.told();
        assert_eq!(told.len(), count, "{}", act.word);
        assert_eq!(told.last(), Some(&told_move_it()), "{}", act.word);
        let requests = tab.requests();
        assert_eq!(requests.len(), 1, "{requests:?}");
        assert!(requests[0].starts_with(&sent), "{requests:?}");
    }
}

#[test]
fn a_command_on_an_earlier_work() {
    let tab = Tab::answered_with(vec![NOTE.done_with(MOVE_IT), done_on_the_lift()]);

    assert_done(&mut tab.act(NOTE));
    assert_done(&mut tab.command(&NOTE_ON_THE_LIFT));

    assert_eq!(
        tab.terminal.told(),
        [told_move_it(), told("Oil it", OIL_THE_LIFT)]
    );
}

#[test]
fn a_start_of_a_work_that_the_session_holds_already() {
    let tab = Tab::answered_with(vec![START.done_with(MOVE_IT)]);

    assert_done(&mut tab.command(&[
        "start",
        "move-the-button",
        "--what",
        "x",
        "--request",
        "Move it down",
    ]));

    assert_eq!(tab.terminal.told(), [told_move_it()]);
}

#[test]
fn a_command_that_gives_the_only_work_back_or_ends_it() {
    for act in [RELEASE, COMPLETE] {
        let tab = Tab::answered_with(vec![act.done_with(MOVE_IT)]);

        assert_done(&mut tab.act(act));

        assert_eq!(tab.terminal.told(), [told_no_work()]);
        assert_eq!(tab.requests().len(), 1);
    }
}

#[test]
fn a_work_that_is_given_back_with_what_comes_next() {
    let tab = Tab::answered_with(both_done_with(RELEASE_WITH_NEXT, MOVE_IT));

    assert_done(&mut tab.act(RELEASE_WITH_NEXT));

    assert_eq!(tab.terminal.told(), [told_no_work()]);
    assert_eq!(
        tab.requests(),
        [patched(r#"{"next":"Look at the phone"}"#), given_back()]
    );
}

#[test]
fn a_command_that_gives_one_of_several_works_back_or_ends_it() {
    for (act, sent) in [
        (COMPLETE, patched(r#"{"state":"done"}"#)),
        (RELEASE, given_back()),
    ] {
        let tab = Tab::answered_with(vec![act.done_with(MOVE_IT), done_on_the_lift()]);

        assert_done(&mut tab.act(act));
        assert_done(&mut tab.command(&NOTE_ON_THE_LIFT));

        assert_eq!(
            tab.terminal.told(),
            [told_no_work(), told("Oil it", OIL_THE_LIFT)]
        );
        assert_eq!(
            tab.requests(),
            [
                sent,
                patched(r#"{"waits":"oil"}"#).replace(NAME, OIL_THE_LIFT)
            ]
        );
    }
}
