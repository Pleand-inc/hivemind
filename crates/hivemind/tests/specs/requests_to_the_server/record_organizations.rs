#![cfg(test)]

use crate::session_on_the_record::{
    Act, CLAIM, EACH_THAT_WRITES, NOTE_WITH_A_BRANCH, RELEASE_WITH_NEXT, S, SessionOnTheRecord,
    assert_done, both_done_with, path_of_the_holder,
};

const ACTS_OF_TWO_REQUESTS: [Act; 2] = [NOTE_WITH_A_BRANCH, RELEASE_WITH_NEXT];

fn lines_of_each_command(options: &[&str], answered: &str) -> Vec<String> {
    let replies = EACH_THAT_WRITES
        .map(|act| act.done_with(answered))
        .into_iter()
        .chain(
            ACTS_OF_TWO_REQUESTS
                .map(|act| both_done_with(act, answered))
                .concat(),
        )
        .collect();
    let session = SessionOnTheRecord::with(replies);
    for act in EACH_THAT_WRITES.into_iter().chain(ACTS_OF_TWO_REQUESTS) {
        assert_done(&session.runs(act.words_with(options)));
    }
    session
        .seen()
        .requests
        .into_iter()
        .map(|request| {
            assert!(!request.body.contains("organization"), "{}", request.body);
            assert!(!request.body.contains("session"), "{}", request.body);
            request.line.strip_suffix(" HTTP/1.1").unwrap().to_owned()
        })
        .collect()
}

fn line_of_a_claim_for(organization: &str) -> String {
    let answered = format!(r#","organization":{organization:?}"#);
    let session = SessionOnTheRecord::with(vec![CLAIM.done_with(&answered)]);

    assert_done(&session.runs(CLAIM.words_with(&["--organization", organization])));

    session.said().concat()
}

fn claimed_with_the_query(query: &str) -> String {
    format!("PUT {}?{query} {{}}", path_of_the_holder(S))
}

#[test]
fn an_organization_none_and_nothing_said() {
    let session = format!("?session={S}");
    for (options, answered, word) in [
        (
            &["--organization", "Lifts & Sons"][..],
            r#","organization":"Lifts & Sons""#,
            Some("organization=Lifts%20%26%20Sons"),
        ),
        (
            &["--organization", "org-1"],
            r#","organization":"org-1""#,
            Some("organization=org-1"),
        ),
        (
            &["--without-organization"],
            r#","organization":null"#,
            Some("organization="),
        ),
        (&[], "", None),
    ] {
        let lines = lines_of_each_command(options, answered);

        assert_eq!(
            lines.len(),
            EACH_THAT_WRITES.len() + 2 * ACTS_OF_TWO_REQUESTS.len()
        );
        for line in lines {
            let query = match (line.contains("/holders/"), word) {
                (true, None) => String::new(),
                (true, Some(word)) => format!("?{word}"),
                (false, None) => session.clone(),
                (false, Some(word)) => format!("{session}&{word}"),
            };
            let path = line.split('?').next().unwrap();
            assert_eq!(line, format!("{path}{query}"));
        }
    }
}

#[test]
fn characters_that_a_query_would_read_otherwise() {
    for (organization, query) in [
        (
            "a+b=c&d?e#f/g%20h \u{e9}",
            "organization=a%2Bb%3Dc%26d%3Fe%23f%2Fg%2520h%20%C3%A9",
        ),
        ("Az09-._~", "organization=Az09-._~"),
    ] {
        assert_eq!(
            line_of_a_claim_for(organization),
            claimed_with_the_query(query)
        );
    }
}

#[test]
fn characters_that_some_encoders_leave_as_they_are() {
    assert_eq!(
        line_of_a_claim_for("!'()*:;@,$"),
        claimed_with_the_query("organization=%21%27%28%29%2A%3A%3B%40%2C%24")
    );
}
