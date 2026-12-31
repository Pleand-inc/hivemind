#![cfg(test)]

use std::thread;
use std::time::Duration;

use serde::Deserialize;

use super::redirects::redirect;
use crate::appending::{
    FREE, HELD, Listed, NOT_READ_IN_ACME, OF_LIFTS, OF_NONE, appends, appends_oil_it, claim_done,
    done_after, requests_for_a_free_work, requests_for_a_held_work, the_list,
};
use crate::server::{Reply, TestServer};
use crate::session_on_the_record::{
    APPEND, CLAIM, NAME, RELEASE, S, SessionOnTheRecord, assert_done, refused_with,
};

const OF_EVERY_KIND: &str = " \"half\" \\ of\n\nit\t\u{e9} \u{1f6e0} ";
const ANOTHER_OF_EVERY_KIND: &str = " \"whole\" \\ of\n\nit\t\u{e9} \u{1f6e0} ";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sent {
    parts: Vec<String>,
}

#[test]
fn a_work_that_nobody_holds() {
    let session = SessionOnTheRecord::with(done_after(FREE, ""));
    let address = session.server.address();
    session
        .computer
        .replace_in_the_settings(&address, &format!("{address}/hivemind"));

    assert_done(&session.runs(APPEND.words()));

    assert_eq!(
        session.said(),
        requests_for_a_free_work().map(|said| said.replacen(" /", " /hivemind/", 1))
    );
}

#[test]
fn a_work_that_the_session_holds() {
    let appending = appends_oil_it(done_after(HELD, ""));

    assert_eq!(appending.said, requests_for_a_held_work());
}

#[test]
fn no_part_to_write() {
    let words = ["append", NAME, "--part", "Left"].map(str::to_owned);
    let [list, claim, _, release] = requests_for_a_free_work();
    for (listed, requests) in [
        (FREE, vec![list.clone(), claim.clone(), release]),
        (HELD, vec![list, claim]),
    ] {
        let appending = appends(vec![listed.reply(), claim_done(""), RELEASE.done()], &words);

        assert_eq!(appending.said, requests);
    }
}

#[test]
fn texts_of_every_kind() {
    let work_with = |parts: &[&str]| {
        let parts: Vec<_> = parts
            .iter()
            .map(|part| {
                format!(
                    r#"{{"text":{},"done":false}}"#,
                    serde_json::to_string(part).unwrap()
                )
            })
            .collect();
        CLAIM.done_with(&format!(
            r#","request":"Move it","parts":[{}]"#,
            parts.join(",")
        ))
    };
    let session = SessionOnTheRecord::with(vec![
        FREE.reply(),
        work_with(&[OF_EVERY_KIND]),
        work_with(&[OF_EVERY_KIND, ANOTHER_OF_EVERY_KIND]),
        RELEASE.done(),
    ]);

    assert_done(&session.runs(["append", NAME, "--part", ANOTHER_OF_EVERY_KIND]));

    let sent: Sent = serde_json::from_str(&session.bodies()[2]).unwrap();
    assert_eq!(sent.parts, [OF_EVERY_KIND, ANOTHER_OF_EVERY_KIND]);
}

#[test]
fn a_text_that_the_list_shortens() {
    for (list, count) in [(FREE, 4), (HELD, 3)] {
        let mut replies = done_after(list, "");
        replies[0] = Reply::of(200, &list.text().replace("Left", "Le…"));

        assert_eq!(
            appends_oil_it(replies).said,
            requests_for_a_free_work()[..count]
        );
    }
}

#[test]
fn a_list_or_a_claim_that_did_not_do_what_it_asks() {
    for (replies, count) in [
        (vec![Reply::of(500, "")], 1),
        (vec![Reply::closed()], 1),
        (vec![FREE.reply(), refused_with("held", "")], 2),
        (vec![FREE.reply(), Reply::of(500, "")], 2),
        (vec![FREE.reply(), Reply::closed()], 2),
    ] {
        let appending = appends_oil_it(replies);

        appending.line();
        assert_eq!(appending.said, requests_for_a_free_work()[..count]);
    }
}

#[test]
fn a_list_that_does_not_tell_whether_the_session_holds_the_work() {
    let list = Listed {
        free: &[],
        beside: NOT_READ_IN_ACME,
        ..FREE
    };

    let appending = appends_oil_it(done_after(list, ""));

    assert_eq!(appending.said, [the_list()]);
}

#[test]
fn silence_at_each_request() {
    thread::scope(|scope| {
        for (replies, count) in [
            (vec![Reply::silence()], 1),
            (vec![FREE.reply(), Reply::silence()], 2),
            (
                vec![
                    FREE.reply(),
                    claim_done(""),
                    Reply::silence(),
                    Reply::silence(),
                ],
                4,
            ),
        ] {
            scope.spawn(move || {
                let waits = if count == 4 { 20 } else { 10 };

                let appending = appends_oil_it(replies);

                appending.line();
                assert_eq!(appending.said, requests_for_a_free_work()[..count]);
                let limits = Duration::from_millis(waits * 990)..Duration::from_secs(waits + 4);
                let lasted = appending.ran.lasted;
                assert!(limits.contains(&lasted), "{lasted:?}");
            });
        }
    });
}

#[test]
fn the_key_and_another_address() {
    let session = SessionOnTheRecord::with(done_after(FREE, ""));
    assert_done(&session.runs(APPEND.words()));
    let requests = session.seen().requests;
    assert_eq!(requests.len(), 4);
    for request in requests {
        assert_eq!(request.header("authorization"), Some("Bearer k-3f9a"));
    }

    let another = TestServer::with(Vec::new());
    let address = format!("{}/works", another.address());
    let redirected = appends_oil_it(vec![FREE.reply(), redirect(307, &address)]);
    redirected.line();
    assert_eq!(redirected.said, requests_for_a_free_work()[..2]);
    assert_eq!(another.seen().connections, 0);
}

#[test]
fn parts_that_were_not_written() {
    thread::scope(|scope| {
        for reply in [
            refused_with("bad-request", ""),
            Reply::of(500, ""),
            Reply::closed(),
            Reply::silence(),
        ] {
            scope.spawn(move || {
                let replies = vec![FREE.reply(), claim_done(""), reply, RELEASE.done()];

                let appending = appends_oil_it(replies);

                appending.line();
                assert_eq!(appending.said, requests_for_a_free_work());
            });
        }
    });
}

fn queries_of(list: Listed, options: &[&str], answered: &str) -> Vec<String> {
    let appending = appends(done_after(list, answered), &APPEND.words_with(options));
    assert_done(&appending.ran);
    assert_eq!(appending.said[0], the_list());
    appending.said[1..]
        .iter()
        .map(|said| {
            let path = said.split(' ').nth(1).unwrap();
            path.split_once('?')
                .map_or("", |(_, query)| query)
                .replace(&format!("session={S}"), "")
                .trim_start_matches('&')
                .to_owned()
        })
        .collect()
}

#[test]
fn an_organization() {
    for (options, answered, query) in [
        (
            &["--organization", "Lifts & Sons"][..],
            OF_LIFTS,
            "organization=Lifts%20%26%20Sons",
        ),
        (&["--without-organization"], OF_NONE, "organization="),
        (&[], "", ""),
    ] {
        assert_eq!(queries_of(FREE, options, answered), [query; 3]);
    }
}

#[test]
fn a_work_that_the_session_holds_in_an_organization() {
    for (yours, answered, query) in [
        (&[OF_LIFTS], OF_LIFTS, "organization=Lifts%20%26%20Sons"),
        (&[OF_NONE], OF_NONE, "organization="),
    ] {
        let list = Listed { yours, ..HELD };

        assert_eq!(queries_of(list, &[], answered), [query; 2]);
    }
}
