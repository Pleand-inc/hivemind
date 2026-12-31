#![cfg(test)]

use crate::appending::{
    Appending, FREE, HELD, appends, appends_oil_it, claim_done, done_after,
    requests_for_a_free_work, requests_for_a_held_work, the_list,
};
use crate::server::Reply;
use crate::session_on_the_record::{
    APPEND, Act, CLAIM, NAME, RELEASE, SessionOnTheRecord, assert_done, assert_holds_each,
    given_back, line_of_a_failure, patched, refused_with,
};

const TWO_PARTS: &str = r"  move-the-button
    request: Move it
    part 1, not done: Left
    part 2, done: Right
";
const PARTS_THERE_BEFORE: &str =
    "The work had these of the given parts already, and this command did not write them again: ";

fn words_with(parts: &[&str]) -> Vec<String> {
    let options = parts.iter().flat_map(|part| ["--part", part]);
    ["append", NAME]
        .into_iter()
        .chain(options)
        .map(str::to_owned)
        .collect()
}

fn work_with_the_parts(parts: &[&str]) -> Reply {
    let parts: Vec<_> = parts
        .iter()
        .map(|part| format!(r#"{{"text":{part:?},"done":{}}}"#, *part == "Right"))
        .collect();
    CLAIM.done_with(&format!(
        r#","request":"Move it","parts":[{}]"#,
        parts.join(",")
    ))
}

fn appends_to_a_free_work(new: &[&str]) -> Appending {
    let parts = [&["Left", "Right"], new].concat();
    appends(
        vec![
            FREE.reply(),
            claim_done(""),
            work_with_the_parts(&parts),
            RELEASE.done(),
        ],
        &words_with(new),
    )
}

fn sent_parts(parts: &[&str]) -> String {
    patched(&format!(
        r#"{{"parts":{}}}"#,
        format!("{parts:?}").replace("\", \"", "\",\"")
    ))
}

#[test]
fn two_parts_behind_two_others() {
    const OTHERS: &str = r#","what":"a","progress":"b","waits":"c","next":"d","branches":[{"repository":"engine","name":"feat/move"}]"#;
    let after = Act {
        request: r#","request":"Move it","parts":[{"text":"Left","done":false},{"text":"Right","done":true},{"text":"Oil it","done":false},{"text":"Buy oil","done":false}]"#,
        ..CLAIM
    };

    let appending = appends(
        vec![
            FREE.reply(),
            claim_done(OTHERS),
            after.done_with(OTHERS),
            RELEASE.done(),
        ],
        &words_with(&["Oil it", "Buy oil"]),
    );

    assert_done(&appending.ran);
    assert_eq!(
        appending.ran.output,
        r"Held by no session:
  move-the-button
    request: Move it
    part 1, not done: Left
    part 2, done: Right
    part 3, not done: Oil it
    part 4, not done: Buy oil
    what: a
    progress: b
    waits: c
    next: d
    branch: engine:feat/move
"
    );
    let [list, claim, _, release] = requests_for_a_free_work();
    assert_eq!(
        appending.said,
        [
            list,
            claim,
            sent_parts(&["Left", "Right", "Oil it", "Buy oil"]),
            release
        ]
    );
}

#[test]
fn a_work_with_a_request_and_no_part() {
    let appending = appends_oil_it(vec![
        FREE.reply(),
        CLAIM.done_with(r#","request":"Move it""#),
        work_with_the_parts(&["Oil it"]),
        RELEASE.done(),
    ]);

    assert_done(&appending.ran);
    assert_eq!(appending.said[2], sent_parts(&["Oil it"]));
}

#[test]
fn a_list_that_shortens_a_text() {
    for (list, count) in [(FREE, 4), (HELD, 3)] {
        let mut replies = done_after(list, "");
        replies[0] = Reply::of(200, &list.text().replace("Left", "Le…"));

        let appending = appends_oil_it(replies);

        assert_done(&appending.ran);
        assert_eq!(appending.said, requests_for_a_free_work()[..count]);
        assert_holds_each(&appending.ran.output, &["part 1, not done: Left\n"]);
    }
}

#[test]
fn parts_that_look_like_options() {
    let new = ["--part", "- oil it"];

    let appending = appends_to_a_free_work(&new);

    assert_done(&appending.ran);
    assert_eq!(
        appending.said[2],
        sent_parts(&["Left", "Right", "--part", "- oil it"])
    );
}

#[test]
fn a_work_that_this_session_holds() {
    let appending = appends_oil_it(done_after(HELD, ""));

    assert_done(&appending.ran);
    assert_eq!(
        appending.ran.output,
        format!("Held by this session:\n{TWO_PARTS}    part 3, not done: Oil it\n")
    );
    assert_eq!(appending.said, requests_for_a_held_work());
}

#[test]
fn a_work_that_nobody_holds() {
    let appending = appends_oil_it(done_after(FREE, ""));

    assert_done(&appending.ran);
    assert_eq!(
        appending.ran.output,
        format!("Held by no session:\n{TWO_PARTS}    part 3, not done: Oil it\n")
    );
    assert_eq!(appending.said, requests_for_a_free_work());
}

#[test]
fn the_parts_of_a_held_work_are_not_written() {
    for replies in [
        vec![claim_done(""), refused_with("bad-request", "")],
        vec![refused_with("missing", "")],
        vec![Reply::of(500, "")],
        vec![claim_done(""), Reply::of(500, "")],
        vec![Reply::closed()],
        vec![claim_done(""), Reply::closed()],
    ] {
        let count = 1 + replies.len();

        let appending = appends_oil_it([vec![HELD.reply()], replies].concat());

        appending.line();
        assert_eq!(appending.said, requests_for_a_held_work()[..count]);
    }
}

#[test]
fn a_work_that_is_not_given_its_parts() {
    for reply in [refused_with("bad-request", ""), Reply::of(500, "")] {
        let appending = appends_oil_it(vec![FREE.reply(), claim_done(""), reply, RELEASE.done()]);

        appending.line();
        assert_eq!(appending.said, requests_for_a_free_work());
    }
}

#[test]
fn another_work_that_this_session_holds() {
    let mut replies = done_after(FREE, "");
    replies[0] = Reply::of(200, &HELD.text().replace(NAME, "paint-the-door"));

    let appending = appends_oil_it(replies);

    assert_done(&appending.ran);
    assert_eq!(appending.said.last(), Some(&given_back()));
}

#[test]
fn one_of_two_parts_is_there() {
    let appending = appends(done_after(FREE, ""), &words_with(&["Right", "Oil it"]));

    assert_done(&appending.ran);
    assert_eq!(
        appending.ran.output,
        format!(
            "Held by no session:\n{TWO_PARTS}    part 3, not done: Oil it\n{PARTS_THERE_BEFORE}part 2.\n"
        )
    );
    assert_eq!(appending.said, requests_for_a_free_work());
}

#[test]
fn each_part_is_there() {
    let [list, claim, _, release] = requests_for_a_free_work();
    for (listed, line, requests) in [
        (
            FREE,
            "Held by no session:",
            vec![list.clone(), claim.clone(), release],
        ),
        (HELD, "Held by this session:", vec![list, claim]),
    ] {
        let appending = appends(
            vec![listed.reply(), claim_done(""), RELEASE.done()],
            &words_with(&["Right", "Left"]),
        );

        assert_done(&appending.ran);
        assert_eq!(
            appending.ran.output,
            format!("{line}\n{TWO_PARTS}{PARTS_THERE_BEFORE}part 1, part 2.\n")
        );
        assert_eq!(appending.said, requests);
    }
}

#[test]
fn texts_that_are_nearly_the_same() {
    let new = ["left", "Left ", "Lef"];

    let appending = appends_to_a_free_work(&new);

    assert_done(&appending.ran);
    assert_eq!(
        appending.said[2],
        sent_parts(&["Left", "Right", "left", "Left ", "Lef"])
    );
}

#[test]
fn one_text_twice() {
    let refused = appends(
        vec![
            FREE.reply(),
            claim_done(""),
            refused_with("bad-request", ""),
            RELEASE.done(),
        ],
        &words_with(&["Oil it", "Oil it"]),
    );
    let there_before = appends(
        vec![FREE.reply(), claim_done(""), RELEASE.done()],
        &words_with(&["Left", "Left"]),
    );

    assert_holds_each(&refused.line(), &["one part stands twice"]);
    assert_eq!(
        refused.said[2],
        sent_parts(&["Left", "Right", "Oil it", "Oil it"])
    );
    assert_done(&there_before.ran);
    assert!(
        there_before
            .ran
            .output
            .ends_with(&format!("{PARTS_THERE_BEFORE}part 1.\n")),
        "{}",
        there_before.ran.output
    );
    assert_eq!(there_before.said.len(), 3);
}

#[test]
fn the_command_is_run_again() {
    let session = SessionOnTheRecord::with(vec![
        FREE.reply(),
        claim_done(""),
        Reply::closed(),
        RELEASE.done(),
        FREE.reply(),
        APPEND.done(),
        RELEASE.done(),
    ]);

    line_of_a_failure(&session.runs(APPEND.words()));
    let again = session.runs(APPEND.words());

    assert_done(&again);
    let [list, claim, parts, release] = requests_for_a_free_work();
    assert_eq!(
        session.said(),
        [
            list,
            claim.clone(),
            parts,
            release.clone(),
            the_list(),
            claim,
            release
        ]
    );
}
