#![cfg(test)]

use hivemind::record_of_works::Works;

use crate::server::Reply;
use crate::session_on_the_record::{
    Act, Counted, EACH_BUT_RELEASE, NAME, OPEN, OPEN_FOR_A_PERSON, RELEASE, RELEASE_WITH_NEXT,
    SessionOnTheRecord, assert_done, assert_holds_each, counted_with, line_of_a_failure, listed,
};

const HOLDER: &str = r#""holder":{"session":"9f8e7d6c"}"#;
const OPENER: &str = r#""opener":{"session":"0a1b2c3d"}"#;
const EACH_LIST: [&str; 4] = ["yours", "others", "free", "done"];

fn list_of(works: &str, list: &str) -> String {
    let lists = EACH_LIST
        .map(|name| format!(r#""{name}":[{}]"#, if name == list { works } else { "" }))
        .join(",");
    format!("{{{lists}}}")
}

fn entry_in(list: &str, values: &str) -> String {
    let holder = if list == "others" {
        format!(",{HOLDER}")
    } else {
        String::new()
    };
    format!(r#"{{"name":"{list}-lift"{holder}{values}}}"#)
}

fn list_with_an_entry_in_each(values: &str) -> String {
    let lists = EACH_LIST
        .map(|list| format!(r#""{list}":[{}]"#, entry_in(list, values)))
        .join(",");
    format!("{{{lists}}}")
}

fn works_in(answer: &str) -> Works {
    serde_json::from_str(answer).unwrap()
}

fn output_of(answer: &str) -> String {
    let ran = listed(answer);
    assert_done(&ran);
    ran.output
}

fn assert_no_list(answer: &str) {
    assert_holds_each(
        &line_of_a_failure(&listed(answer)),
        &["The works were not read"],
    );
}

fn assert_free_entry(values: &str, lines: &str) {
    assert_eq!(
        output_of(&list_of(&entry_in("free", values), "free")),
        format!(
            "Held by this session:\n  none\nHeld by other sessions:\n  none\nHeld by no session:\n  free-lift\n{lines}"
        ),
        "{values}"
    );
}

fn four_works_marked_with(mark: &str) -> [String; 4] {
    [
        format!(r#","{mark}":true"#),
        format!(r#","{mark}":false"#),
        format!(r#","{mark}":null"#),
        String::new(),
    ]
}

#[test]
fn the_opener_in_each_list() {
    let answer = list_with_an_entry_in_each(
        r#","opener":{"session":"0a1b2c3d","computer":"ada-laptop","person":"Ada Park"}"#,
    );
    let works = works_in(&answer);

    let done = works.done.unwrap();
    for work in [
        &works.yours[0],
        &works.others[0].listed,
        &works.free[0].listed,
        &done[0],
    ] {
        let opener = work.opener.as_ref().unwrap();
        assert_eq!(opener.session, "0a1b2c3d");
        assert_eq!(opener.computer.as_deref(), Some("ada-laptop"));
        assert_eq!(opener.person.as_deref(), Some("Ada Park"));
    }
    assert_eq!(
        output_of(&answer)
            .matches("    opener: 0a1b2c3d of Ada Park on ada-laptop\n")
            .count(),
        3
    );
}

#[test]
fn an_opener_of_which_little_is_known_and_none() {
    const SESSION_ALONE: &str = "    opener: 0a1b2c3d\n";
    for (opener, line) in [
        (r#","opener":{"session":"0a1b2c3d"}"#, SESSION_ALONE),
        (
            r#","opener":{"session":"0a1b2c3d","computer":null,"person":null,"mood":"good"}"#,
            SESSION_ALONE,
        ),
        (r#","opener":null"#, ""),
        ("", ""),
    ] {
        assert_free_entry(opener, line);
    }
}

#[test]
fn an_opener_of_another_form() {
    for opener in [
        r#""0a1b2c3d""#,
        "{}",
        r#"{"session":"0a1b2c3d","computer":7}"#,
        r#"{"session":"0a1b2c3d","person":7}"#,
    ] {
        assert_no_list(&list_of(
            &entry_in("free", &format!(r#","opener":{opener}"#)),
            "free",
        ));
    }
}

#[test]
fn the_person_in_each_list() {
    assert_eq!(
        output_of(&list_with_an_entry_in_each(r#","for":"Ada Park""#)),
        r"Held by this session:
  yours-lift
    for: Ada Park
Opened by this session for a person:
  done-lift
    done
    for: Ada Park
Held by other sessions:
  others-lift
    holder: 9f8e7d6c
    for: Ada Park
Held by no session:
  free-lift
    for: Ada Park
"
    );
}

#[test]
fn nobody_is_named() {
    for person in [r#","for":null"#, r#","for":"""#, ""] {
        assert_free_entry(person, "");
    }
}

#[test]
fn a_person_of_another_form() {
    for person in ["7", r#"{"person":"Ada Park"}"#] {
        assert_no_list(&list_of(
            &entry_in("free", &format!(r#","for":{person}"#)),
            "free",
        ));
    }
}

#[test]
fn a_person_in_the_answer() {
    for person in ["ada", "Ada Park"] {
        let session =
            SessionOnTheRecord::with(vec![OPEN.done_with(&format!(r#","for":"{person}""#))]);

        let ran = session.runs(OPEN.words_with(&["--for", "ada"]));

        assert_done(&ran);
        assert_eq!(
            ran.output,
            format!("Held by no session:\n  {NAME}\n    for: {person}\n")
        );
    }
}

#[test]
fn no_person_in_the_answer() {
    for person in [r#","for":null"#, r#","for":"""#, r#","for":7"#, ""] {
        assert_eq!(
            counted_with(
                OPEN_FOR_A_PERSON.done_with(person),
                &OPEN_FOR_A_PERSON.words()
            ),
            Counted::Neither,
            "{person}"
        );
    }
}

fn replies_with_a_person(act: Act, person: &str) -> Vec<Reply> {
    let first = act.done_with(person);
    if act.word == RELEASE.word {
        vec![first, RELEASE.done()]
    } else {
        vec![first]
    }
}

#[test]
fn a_person_in_the_answer_to_another_command() {
    for act in EACH_BUT_RELEASE.into_iter().chain([RELEASE_WITH_NEXT]) {
        for person in [r#","for":"Ada Park""#, r#","for":null"#, r#","for":7"#] {
            let session = SessionOnTheRecord::with(replies_with_a_person(act, person));

            let ran = session.runs(act.words());

            assert_done(&ran);
            assert!(!ran.output.contains("for:"), "{act:?}: {}", ran.output);
        }
    }
}

#[test]
fn a_work_for_the_person_of_the_computer() {
    let works = four_works_marked_with("forYou")
        .map(|mark| entry_in("free", &format!(",{OPENER}{mark}")))
        .join(",");
    let entry = "  free-lift\n    opener: 0a1b2c3d\n";

    assert_eq!(
        output_of(&list_of(&works, "free")),
        format!(
            "Held by this session:\n  none\nFor the person of this computer, and held by no session:\n{entry}Held by other sessions:\n  none\nHeld by no session:\n{}",
            entry.repeat(3)
        )
    );
    assert_no_list(&list_of(&entry_in("free", r#","forYou":"yes""#), "free"));
}

#[test]
fn a_work_for_the_person_of_the_computer_in_each_other_list() {
    let works = works_in(&list_with_an_entry_in_each(r#","forYou":true"#));

    assert!(works.yours[0].is_for_the_person_of_the_computer());
    assert!(works.others[0].listed.is_for_the_person_of_the_computer());
    assert!(works.done.unwrap()[0].is_for_the_person_of_the_computer());
    for list in ["yours", "others", "done"] {
        assert_no_list(&list_of(&entry_in(list, r#","forYou":"yes""#), list));
    }
}

#[test]
fn a_work_that_the_session_opened() {
    let works = four_works_marked_with("youOpened")
        .map(|mark| entry_in("others", &format!(",{OPENER}{mark}")))
        .join(",");

    assert_eq!(
        output_of(&list_of(&works, "others")),
        format!(
            "Held by this session:\n  none\nOpened by this session for a person:\n  others-lift\n    holder: 9f8e7d6c\nHeld by other sessions:\n{}Held by no session:\n  none\n",
            "  others-lift\n    holder: 9f8e7d6c\n    opener: 0a1b2c3d\n".repeat(3)
        )
    );
    assert_no_list(&list_of(
        &entry_in("others", r#","youOpened":"yes""#),
        "others",
    ));
}

#[test]
fn a_work_that_the_session_opened_in_each_other_list() {
    let works = works_in(&list_with_an_entry_in_each(r#","youOpened":true"#));

    assert!(works.yours[0].was_opened_by_the_session());
    assert!(works.free[0].listed.was_opened_by_the_session());
    assert!(works.done.unwrap()[0].was_opened_by_the_session());
    for list in ["yours", "free", "done"] {
        assert_no_list(&list_of(&entry_in(list, r#","youOpened":"yes""#), list));
    }
}

fn assert_opened(works: &str, entries: &str) {
    assert_eq!(
        output_of(&list_of(works, "done")),
        format!(
            "Held by this session:\n  none\nOpened by this session for a person:\n{entries}Held by other sessions:\n  none\nHeld by no session:\n  none\n"
        )
    );
}

#[test]
fn works_that_are_done() {
    assert_opened(
        r#"{"name":"oil-the-lift","request":"r","parts":[{"text":"x","done":false},{"text":"y","done":true}],"what":"a","progress":"b","waits":"c","next":"d","branches":[{"repository":"engine","name":"feat/a","pullRequest":12}],"organization":"Acme","youOpened":true},{"name":"sweep-the-hall"}"#,
        r"  oil-the-lift
    organization: Acme
    done
    request: r
    part 1, not done: x
    part 2, done: y
    what: a
    progress: b
    waits: c
    next: d
    branch: engine:feat/a #12
  sweep-the-hall
    done
",
    );
}

#[test]
fn a_work_that_is_done_without_the_mark_of_the_session_that_opened_it() {
    assert_opened(
        r#"{"name":"oil-the-lift","youOpened":false},{"name":"sweep-the-hall","youOpened":null}"#,
        "  oil-the-lift\n    done\n  sweep-the-hall\n    done\n",
    );
}

#[test]
fn none_that_is_done() {
    let three_works = ["yours", "others", "free"]
        .map(|list| format!(r#""{list}":[{}]"#, entry_in(list, "")))
        .join(",");
    for done in ["", r#","done":null"#, r#","done":[]"#] {
        assert_eq!(
            output_of(&format!("{{{three_works}{done}}}")),
            "Held by this session:\n  yours-lift\nHeld by other sessions:\n  others-lift\n    holder: 9f8e7d6c\nHeld by no session:\n  free-lift\n",
            "{done}"
        );
    }
}

#[test]
fn a_list_of_another_form() {
    for done in ["{}", r#"[{"what":"a"}]"#] {
        assert_no_list(&format!(
            r#"{{"yours":[],"others":[],"free":[],"done":{done}}}"#
        ));
    }
}
