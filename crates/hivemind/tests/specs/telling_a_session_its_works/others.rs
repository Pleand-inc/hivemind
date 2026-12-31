#![cfg(test)]

use super::{HOLDS_MOVE_THE_BUTTON, Start, numbers_beside_those_let_go_of, numbers_of};
use crate::session_on_the_record::assert_holds_each;

const VALUES: [&str; 10] = [
    "Umbrella",
    "Repaint it",
    "Sand it first",
    "The what of it",
    "The progress of it",
    "The waiting of it",
    "The next of it",
    "walls",
    "feat/paint",
    "4711",
];

fn work_with_every_value(name: &str) -> String {
    let [
        organization,
        request,
        part,
        what,
        progress,
        waits,
        next,
        repository,
        branch,
        number,
    ] = VALUES;
    format!(
        r#""name":"{name}","organization":"{organization}","request":"{request}","parts":[{{"text":"{part}","done":false}}],"what":"{what}","progress":"{progress}","waits":"{waits}","next":"{next}","branches":[{{"repository":"{repository}","name":"{branch}","pullRequest":{number}}}]"#
    )
}

#[test]
fn works_with_every_value() {
    let held = work_with_every_value("paint-the-door");
    let free = work_with_every_value("air-the-attic");
    let start = Start::answered_with(&format!(
        r#"{{"yours":[],"others":[{{{held},"holder":{{"session":"0a1b2c3d","computer":"mill","state":"at-work","workedAt":"yesterday"}}}}],"free":[{{{free}}}]}}"#
    ));

    let reminder = start.reminder();

    assert_holds_each(&reminder, &[&numbers_of(1, 1)]);
    let of_the_holder = ["0a1b2c3d", "mill", "at-work", "yesterday"];
    let names = ["paint-the-door", "air-the-attic"];
    for value in VALUES.iter().chain(&names).chain(&of_the_holder) {
        assert!(!reminder.contains(value), "{value}: {reminder}");
    }
}

#[test]
fn works_that_were_let_go_of() {
    let start = Start::answered_with(
        r#"{"yours":[],"others":[{"name":"paint-the-door","holder":{"session":"0a1b2c3d"}}],"free":[{"name":"oil-the-lift","wasYours":true},{"name":"move-the-button","wasYours":true}]}"#,
    );

    let reminder = start.reminder();

    assert_eq!(
        reminder.lines().last(),
        Some(numbers_beside_those_let_go_of(1, 0).as_str())
    );
}

#[test]
fn works_for_somebody_else() {
    const FOR_BEN: &str = r#""opener":{"session":"0a1b2c3d","computer":"ada-laptop","person":"Ada Park"},"for":"Ben Lee""#;
    let start = Start::answered_with(&format!(
        r#"{{"yours":[],"others":[{{"name":"paint-the-door","holder":{{"session":"9f8e7d6c"}},{FOR_BEN}}}],"free":[{{"name":"air-the-attic",{FOR_BEN}}}]}}"#
    ));

    let reminder = start.reminder();

    assert_eq!(
        reminder.lines().last(),
        Some(numbers_of(1, 1).as_str()),
        "{reminder}"
    );
    for value in ["0a1b2c3d", "ada-laptop", "Ada Park", "Ben Lee"] {
        assert!(!reminder.contains(value), "{value}: {reminder}");
    }
}

#[test]
fn works_for_a_person_beside_others() {
    const HOLDER: &str = r#""holder":{"session":"0a1b2c3d"}"#;
    let opened = format!(r#"{{"name":"oil-the-lift",{HOLDER},"youOpened":true}}"#);
    let held_for_the_person = format!(r#"{{"name":"paint-the-door",{HOLDER},"forYou":true}}"#);
    let of_others = format!("{opened},{held_for_the_person}");
    let each_of_others = format!(r#"{of_others},{{"name":"wash-the-stairs",{HOLDER}}}"#);
    let free = r#"{"name":"air-the-attic","forYou":true},{"name":"sweep-the-hall"}"#;
    for (others, free, done, begin) in [
        (
            each_of_others.as_str(),
            free,
            r#"{"name":"move-the-button"}"#,
            "Held by other sessions, beside the ones above: 2. Held by no session, beside the ones above: 1.",
        ),
        (
            &of_others,
            "",
            "",
            "Held by other sessions, beside the ones above: 1. Held by no session: 0.",
        ),
        (
            "",
            free,
            "",
            "Held by other sessions: 0. Held by no session, beside the ones above: 1.",
        ),
    ] {
        let start = Start::answered_with(&format!(
            r#"{{"yours":[],"others":[{others}],"free":[{free}],"done":[{done}]}}"#
        ));

        let reminder = start.reminder();

        let line = reminder.lines().last().unwrap();
        assert!(line.starts_with(begin), "{line}");
    }
}

#[test]
fn two_places_are_missing() {
    for (yours, under_the_label) in [
        ("", "  none that was read"),
        (HOLDS_MOVE_THE_BUTTON, "  move-the-button"),
    ] {
        let start = Start::answered_with(&format!(
            r#"{{"yours":[{yours}],"others":[{{"name":"paint-the-door","holder":{{"session":"0a1b2c3d"}}}}],"free":[],"notRead":["Lifts & Sons",null]}}"#
        ));

        let reminder = start.reminder();

        let numbers = numbers_of(1, 0);
        assert_holds_each(
            &reminder,
            &[&format!(
                "\nHeld by this session:\n{under_the_label}\n{numbers}\n"
            )],
        );
        assert_eq!(
            reminder.lines().last(),
            Some(
                "The server could not read each place. The works of these are missing here: Lifts & Sons, those without an organization. It is not known who holds them, this session among them."
            )
        );
    }
}
