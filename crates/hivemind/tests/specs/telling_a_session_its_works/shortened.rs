#![cfg(test)]

use super::{HOLDS_MOVE_THE_BUTTON, LET_GO_OF, OPENED, Start, WAITS, list_of};
use crate::session_on_the_record::assert_holds_each;

const LIMIT: usize = 10_000;
const SHORTENED: &str =
    "The works are shortened here, and `hivemind work list` prints them as the server gives them.";
const FIELDS: [(&str, &str); 5] = [
    ("request", "r"),
    ("what", "w"),
    ("progress", "p"),
    ("waits", "a"),
    ("next", "n"),
];

struct Parts {
    count: usize,
    characters: usize,
}

fn units_of(text: &str) -> usize {
    text.encode_utf16().count()
}

fn part_in_json(text: &str, done: bool) -> String {
    format!(r#"{{"text":"{text}","done":{done}}}"#)
}

fn work_with_long_texts(name: &str, parts: &Parts) -> String {
    let texts = FIELDS.map(|(field, letter)| format!(r#""{field}":"{}""#, letter.repeat(1_000)));
    let parts: Vec<_> = (1..=parts.count)
        .map(|number| part_in_json(&"t".repeat(parts.characters), number % 2 == 0))
        .collect();
    format!(
        r#"{{"name":"{name}","parts":[{}],{}}}"#,
        parts.join(","),
        texts.join(",")
    )
}

fn entry_with_texts_of(characters: usize, name: &str, parts: usize) -> String {
    let [request, what, progress, waits, next] = FIELDS
        .map(|(field, letter)| format!("    {field}: {}\n", with_its_end(letter, characters)));
    let parts: Vec<_> = (1..=parts)
        .map(|number| {
            let state = if number % 2 == 0 { "done" } else { "not done" };
            let text = with_its_end("t", characters);
            format!("    part {number}, {state}: {text}\n")
        })
        .collect();
    format!(
        "  {name}\n{request}{}{what}{progress}{waits}{next}",
        parts.concat()
    )
}

fn with_its_end(letter: &str, characters: usize) -> String {
    let end = if characters < 1_000 { "…" } else { "" };
    format!("{}{end}", letter.repeat(characters))
}

fn works_with_a_next(count: usize) -> Vec<String> {
    (1..=count)
        .map(|number| format!(r#"{{"name":"work-{number}","next":"{}"}}"#, "x".repeat(300)))
        .collect()
}

fn reminder_of(works: &[String]) -> String {
    Start::answered_with(&list_of(&works.join(","))).reminder()
}

fn works_of_a_reminder_with(units: usize, works: &[String]) -> Vec<String> {
    let last = |characters: usize| {
        let next = "y".repeat(characters);
        [
            works,
            &[format!(r#"{{"name":"the-last","next":"{next}"}}"#)],
        ]
        .concat()
    };
    let with_one_character = units_of(&reminder_of(&last(1)));
    last(units + 1 - with_one_character)
}

fn assert_fits(reminder: &str) {
    let units = units_of(reminder);
    assert!(units <= LIMIT, "{units}");
}

fn assert_holds_as_the_works(reminder: &str, entries: &str) {
    assert_fits(reminder);
    assert_holds_each(
        reminder,
        &[&format!(
            "\nHeld by this session:\n{entries}{SHORTENED}\nHeld by other sessions: 0."
        )],
    );
}

#[test]
fn texts_that_fit() {
    let parts = Parts {
        count: 4,
        characters: 1_000,
    };
    let long = reminder_of(&[work_with_long_texts("move-the-button", &parts)]);
    let entry = entry_with_texts_of(1_000, "move-the-button", 4);
    assert_holds_each(&long, &[&entry]);

    let at_the_limit = reminder_of(&works_of_a_reminder_with(
        LIMIT,
        &[work_with_long_texts("move-the-button", &parts)],
    ));
    assert_eq!(units_of(&at_the_limit), LIMIT);
    assert_holds_each(&at_the_limit, &[&entry]);

    for reminder in [long, at_the_limit] {
        assert!(!reminder.contains("shortened here"), "{reminder}");
    }
}

#[test]
fn texts_that_do_not_fit() {
    let texts = FIELDS.map(|(field, letter)| format!(r#""{field}":"{}""#, letter.repeat(1_000)));
    let work = format!(
        r#"{{"name":"move-the-button",{},"parts":[{},{}]}}"#,
        texts.join(","),
        part_in_json(&"s".repeat(300), false),
        part_in_json(&"t".repeat(301), false)
    );
    let others = works_with_a_next(11);
    let works = works_of_a_reminder_with(LIMIT, &[vec![work], others].concat());
    let at_the_limit = reminder_of(&works);
    assert_eq!(units_of(&at_the_limit), LIMIT);
    assert!(!at_the_limit.contains("shortened here"));
    let one_more: Vec<_> = works
        .iter()
        .map(|work| work.replace(r#""next":"y"#, r#""next":"yy"#))
        .collect();

    let reminder = reminder_of(&one_more);

    assert_fits(&reminder);
    let [request, what, progress, waits, next] =
        FIELDS.map(|(field, letter)| format!("    {field}: {}…\n", letter.repeat(300)));
    let [whole, cut] = ["s", "t"].map(|letter| letter.repeat(300));
    assert_holds_each(
        &reminder,
        &[
            &format!(
                "  move-the-button\n{request}    part 1, not done: {whole}\n    part 2, not done: {cut}…\n{what}{progress}{waits}{next}"
            ),
            &format!("\n{SHORTENED}\nHeld by other sessions: 0."),
        ],
    );
}

#[test]
fn more_works_and_parts_without_end() {
    let five_parts = Parts {
        count: 5,
        characters: 1_000,
    };
    for (count, characters) in [(8, 60), (20, 20)] {
        let names: Vec<_> = (1..=count).map(|number| format!("work-{number}")).collect();
        let works: Vec<_> = names
            .iter()
            .map(|name| work_with_long_texts(name, &five_parts))
            .collect();
        let entries: String = names
            .iter()
            .map(|name| entry_with_texts_of(characters, name, 5))
            .collect();

        assert_holds_as_the_works(&reminder_of(&works), &entries);
    }

    let a_thousand_parts = Parts {
        count: 1_000,
        characters: 30,
    };
    let work = work_with_long_texts("move-the-button", &a_thousand_parts);
    assert_holds_as_the_works(&reminder_of(&[work]), "  move-the-button\n");
}

#[test]
fn more_names_than_fit() {
    let names: Vec<_> = (1..=200).map(|number| format!("{number:0>200}")).collect();
    let works: Vec<_> = names
        .iter()
        .map(|name| format!(r#"{{"name":"{name}"}}"#))
        .collect();

    let reminder = reminder_of(&works);

    assert_fits(&reminder);
    let line_of_one_more_name = 203;
    assert!(units_of(&reminder) + line_of_one_more_name > LIMIT);
    let told = names
        .iter()
        .take_while(|name| reminder.contains(name.as_str()))
        .count();
    assert!(told >= 40, "{told}");
    let lines: Vec<_> = names[..told]
        .iter()
        .map(|name| format!("  {name}\n"))
        .collect();
    let lines = lines.concat();
    let left = names.len() - told;
    assert_holds_each(
        &reminder,
        &[&format!(
            "\nHeld by this session:\n{lines}The works are shortened here, {left} more names are left out, and `hivemind work list` prints them as the server gives them.\nHeld by other sessions: 0."
        )],
    );
}

fn names_of_200_characters(letter: &str) -> Vec<String> {
    (1..=200)
        .map(|number| format!("{letter}{number:0>199}"))
        .collect()
}

fn reminder_with_let_go_of(yours: &[String], names: &[String]) -> String {
    let free: Vec<_> = names
        .iter()
        .map(|name| format!(r#"{{"name":"{name}","wasYours":true}}"#))
        .collect();
    Start::answered_with(&format!(
        r#"{{"yours":[{}],"others":[],"free":[{}]}}"#,
        yours.join(","),
        free.join(",")
    ))
    .reminder()
}

fn count_of_those_in(reminder: &str, names: &[String]) -> usize {
    names
        .iter()
        .take_while(|name| reminder.contains(name.as_str()))
        .count()
}

fn line_on_commands_left_out(count: usize) -> String {
    format!(
        "Left out of these: {count}. `hivemind work list` prints them among those that no session holds.\n"
    )
}

#[test]
fn more_works_that_were_let_go_of_than_fit() {
    let request = "r".repeat(1_000);
    let held = format!(r#"{{"name":"move-the-button","request":"{request}"}}"#);
    let names = names_of_200_characters("f");

    let reminder = reminder_with_let_go_of(&[held], &names);

    assert_fits(&reminder);
    let line_of_one_more_command = 223;
    assert!(units_of(&reminder) + line_of_one_more_command > LIMIT);
    let told = count_of_those_in(&reminder, &names);
    assert!(told >= 35, "{told}");
    let commands: Vec<_> = names[..told]
        .iter()
        .map(|name| format!("  hivemind work claim {name}\n"))
        .collect();
    let commands = commands.concat();
    let left_out = line_on_commands_left_out(names.len() - told);
    assert_holds_each(
        &reminder,
        &[&format!(
            "\nHeld by this session:\n  move-the-button\n{SHORTENED}\n{LET_GO_OF}{commands}{left_out}Held by other sessions: 0."
        )],
    );
}

#[test]
fn more_works_of_both_groups_than_fit() {
    let names = names_of_200_characters("y");
    let yours: Vec<_> = names
        .iter()
        .map(|name| format!(r#"{{"name":"{name}"}}"#))
        .collect();

    let reminder = reminder_with_let_go_of(&yours, &names_of_200_characters("f"));

    assert_fits(&reminder);
    let told = count_of_those_in(&reminder, &names);
    assert!(told >= 40, "{told}");
    let left = names.len() - told;
    let left_out = line_on_commands_left_out(200);
    assert_holds_each(
        &reminder,
        &[&format!(
            "\nThe works are shortened here, {left} more names are left out, and `hivemind work list` prints them as the server gives them.\n{LET_GO_OF}{left_out}Held by other sessions: 0."
        )],
    );
    assert!(!reminder.contains("hivemind work claim"), "{reminder}");
}

#[test]
fn commands_that_do_not_fit_beside_no_work_that_is_held() {
    let names = names_of_200_characters("f");

    let reminder = reminder_with_let_go_of(&[], &names);

    assert_fits(&reminder);
    assert!(!reminder.contains("shortened here"), "{reminder}");
    let left = names.len() - count_of_those_in(&reminder, &names);
    assert_holds_each(
        &reminder,
        &[
            &format!("\nHeld by this session:\n  none\n{LET_GO_OF}"),
            &line_on_commands_left_out(left),
        ],
    );
}

fn marked(work: &str, mark: &str) -> String {
    work.replacen('{', &format!(r#"{{"{mark}":true,"#), 1)
}

fn reminder_beside(yours: &str, free: &[String]) -> String {
    Start::answered_with(&format!(
        r#"{{"yours":[{yours}],"others":[],"free":[{}]}}"#,
        free.join(",")
    ))
    .reminder()
}

fn waiting_entry(entry: &str, name: &str) -> String {
    format!("{entry}    claim: hivemind work claim {name}\n")
}

fn opened_entry(entry: &str, name: &str) -> String {
    let line = format!("  {name}\n");
    entry.replacen(&line, &format!("{line}    held by no session\n"), 1)
}

fn assert_shortens_both_groups(names: &[String], characters: usize) {
    let parts = Parts {
        count: 5,
        characters: 1_000,
    };
    let (waiting, opened) = names.split_at(names.len() / 2);
    let works: Vec<_> = [(waiting, "forYou"), (opened, "youOpened")]
        .iter()
        .flat_map(|(names, mark)| {
            names
                .iter()
                .map(|name| marked(&work_with_long_texts(name, &parts), mark))
        })
        .collect();
    let entry = |name: &String| entry_with_texts_of(characters, name, parts.count);
    let of_the_waiting: String = waiting
        .iter()
        .map(|name| waiting_entry(&entry(name), name))
        .collect();
    let of_the_opened: String = opened
        .iter()
        .map(|name| opened_entry(&entry(name), name))
        .collect();

    let reminder = reminder_beside("", &works);

    assert_fits(&reminder);
    assert_holds_each(
        &reminder,
        &[&format!(
            "\n  none\n{WAITS}{of_the_waiting}{SHORTENED}\n{OPENED}{of_the_opened}{SHORTENED}\nHeld by other sessions: 0."
        )],
    );
}

fn line_on_names_left_out(count: usize) -> String {
    format!(
        "The works are shortened here, {count} more names are left out, and `hivemind work list` prints them as the server gives them.\n"
    )
}

#[test]
fn long_texts_beside_a_work_that_the_session_holds() {
    let request = "r".repeat(5_000);
    let held = format!(r#"{{"name":"move-the-button","request":"{request}"}}"#);
    let long = "l".repeat(2_000);
    let work =
        |name: &str| format!(r#"{{"name":"{name}","request":"{long}","progress":"{long}"}}"#);
    let cut = with_its_end("l", 300);
    let texts = format!("    request: {cut}\n    progress: {cut}\n");

    let reminder = reminder_beside(
        &held,
        &[
            marked(&work("oil-the-lift"), "forYou"),
            marked(&work("air-the-attic"), "youOpened"),
        ],
    );

    assert_fits(&reminder);
    assert_holds_each(
        &reminder,
        &[&format!(
            "\n  move-the-button\n    request: {request}\n{WAITS}  oil-the-lift\n{texts}    claim: hivemind work claim oil-the-lift\n{SHORTENED}\n{OPENED}  air-the-attic\n    held by no session\n{texts}{SHORTENED}\nHeld by other sessions: 0."
        )],
    );
}

#[test]
fn each_kind_of_text() {
    let part = Parts {
        count: 1,
        characters: 1_000,
    };
    let entry = |name: &str| entry_with_texts_of(300, name, 1);

    let reminder = reminder_beside(
        "",
        &[
            marked(&work_with_long_texts("oil-the-lift", &part), "forYou"),
            marked(&work_with_long_texts("air-the-attic", &part), "youOpened"),
        ],
    );

    assert_holds_each(
        &reminder,
        &[
            &waiting_entry(&entry("oil-the-lift"), "oil-the-lift"),
            &opened_entry(&entry("air-the-attic"), "air-the-attic"),
        ],
    );
}

#[test]
fn texts_that_are_shortened_further() {
    for (count, characters) in [(8, 60), (16, 20)] {
        let names: Vec<_> = (1..=count).map(|number| format!("work-{number}")).collect();

        assert_shortens_both_groups(&names, characters);
    }
}

#[test]
fn more_works_that_the_session_opened_than_fit() {
    let names = names_of_200_characters("o");
    let works: Vec<_> = names
        .iter()
        .map(|name| format!(r#"{{"name":"{name}","youOpened":true}}"#))
        .collect();

    let reminder = reminder_beside("", &works);

    assert_fits(&reminder);
    let line_of_one_more_name = 203;
    assert!(units_of(&reminder) + line_of_one_more_name > LIMIT);
    let told = count_of_those_in(&reminder, &names);
    assert!(told >= 40, "{told}");
    let lines: Vec<_> = names[..told]
        .iter()
        .map(|name| format!("  {name}\n"))
        .collect();
    let lines = lines.concat();
    let left_out = line_on_names_left_out(names.len() - told);
    assert_holds_each(
        &reminder,
        &[&format!(
            "\n{OPENED}{lines}{left_out}Held by other sessions: 0."
        )],
    );
}

#[test]
fn more_works_than_fit() {
    let names = names_of_200_characters("w");
    let opened = ["oil-the-lift", "air-the-attic", "sweep-the-hall"]
        .map(|name| format!(r#"{{"name":"{name}","youOpened":true}}"#));
    let works: Vec<_> = names
        .iter()
        .map(|name| format!(r#"{{"name":"{name}","forYou":true}}"#))
        .chain(opened)
        .collect();

    let reminder = reminder_beside("", &works);

    assert_fits(&reminder);
    let line_of_one_more_command = 223;
    assert!(units_of(&reminder) + line_of_one_more_command > LIMIT);
    let told = count_of_those_in(&reminder, &names);
    assert!(told >= 35, "{told}");
    let commands: Vec<_> = names[..told]
        .iter()
        .map(|name| format!("  hivemind work claim {name}\n"))
        .collect();
    let commands = commands.concat();
    let left_out = line_on_names_left_out(names.len() - told);
    let each_opened_left_out = line_on_names_left_out(3);
    assert_holds_each(
        &reminder,
        &[&format!(
            "\n{WAITS}{commands}{left_out}{OPENED}{each_opened_left_out}Held by other sessions: 0."
        )],
    );
}

#[test]
fn each_command_and_only_some_of_the_names_fit() {
    let names = names_of_200_characters("o");
    let works: Vec<_> = names
        .iter()
        .map(|name| format!(r#"{{"name":"{name}","youOpened":true}}"#))
        .chain([r#"{"name":"oil-the-lift","forYou":true}"#.to_owned()])
        .collect();

    let reminder = reminder_beside("", &works);

    assert_fits(&reminder);
    let told = count_of_those_in(&reminder, &names);
    assert!(told > 0, "{reminder}");
    assert_holds_each(
        &reminder,
        &[
            &format!("\n{WAITS}  hivemind work claim oil-the-lift\n{SHORTENED}\n{OPENED}"),
            &line_on_names_left_out(names.len() - told),
        ],
    );
}

#[test]
fn a_work_of_the_session_that_takes_the_room() {
    const FULL: usize = 9_900;
    let [waiting, opened] = ["w", "o"].map(|letter| letter.repeat(150));
    let works = [
        format!(r#"{{"name":"{waiting}","forYou":true}}"#),
        format!(r#"{{"name":"{opened}","youOpened":true}}"#),
    ];
    let reminder_with_a_request_of = |characters: usize| {
        let request = "r".repeat(characters);
        reminder_beside(
            &format!(r#"{{"name":"move-the-button","request":"{request}"}}"#),
            &works,
        )
    };
    let too_long_for_a_name = 9_100;
    let units = units_of(&reminder_with_a_request_of(too_long_for_a_name));
    let characters = too_long_for_a_name + FULL - units;

    let reminder = reminder_with_a_request_of(characters);

    assert_eq!(units_of(&reminder), FULL);
    let request = "r".repeat(characters);
    let left_out = line_on_names_left_out(1);
    assert_holds_each(
        &reminder,
        &[&format!(
            "\nHeld by this session:\n  move-the-button\n    request: {request}\n{WAITS}{left_out}{OPENED}{left_out}Held by other sessions: 0."
        )],
    );
}

#[test]
fn a_work_of_the_session_that_is_shortened_itself() {
    let [held, waiting] = [("h", 11_000), ("w", 1_000)].map(|(letter, count)| letter.repeat(count));
    let cut = with_its_end("h", 300);

    let reminder = reminder_beside(
        &format!(r#"{{"name":"move-the-button","request":"{held}"}}"#),
        &[format!(
            r#"{{"name":"oil-the-lift","forYou":true,"request":"{waiting}"}}"#
        )],
    );

    assert_fits(&reminder);
    assert_holds_each(
        &reminder,
        &[&format!(
            "\n  move-the-button\n    request: {cut}\n{SHORTENED}\n{WAITS}  oil-the-lift\n    request: {waiting}\n    claim: hivemind work claim oil-the-lift\nHeld by other sessions: 0."
        )],
    );
}

#[test]
fn long_names_of_places() {
    let request = "r".repeat(6_000);
    let held = format!(r#"{{"name":"move-the-button","request":"{request}"}}"#);
    let reminder_beside_places_of = |characters: usize| {
        let names: Vec<_> = (0..10)
            .map(|number| number.to_string().repeat(characters))
            .collect();
        let places: Vec<_> = names.iter().map(|name| format!("{name:?}")).collect();
        let reminder = Start::answered_with(&format!(
            r#"{{"yours":[{held}],"others":[],"free":[],"notRead":[{}]}}"#,
            places.join(",")
        ))
        .reminder();
        assert_holds_each(
            &reminder,
            &[&format!("missing here: {}. It is", names.join(", "))],
        );
        reminder
    };

    let with_room = reminder_beside_places_of(500);

    assert_fits(&with_room);
    assert_holds_each(
        &with_room,
        &[&format!("\n    request: {}\n", with_its_end("r", 300))],
    );
    reminder_beside_places_of(1_100);
}

#[test]
fn characters_outside_of_the_first_plane() {
    let emoji = "🚪";
    let with_a_request_of = |count: usize| {
        let request = emoji.repeat(count);
        format!(r#"{{"name":"move-the-button","request":"{request}"}}"#)
    };
    let fillers = works_with_a_next(26);
    let beside = works_of_a_reminder_with(9_002, &[vec![with_a_request_of(1)], fillers].concat());
    assert_eq!(units_of(&reminder_of(&beside)), 9_002);
    let works = [&[with_a_request_of(1_000)], &beside[1..]].concat();

    let reminder = reminder_of(&works);

    assert_fits(&reminder);
    assert_holds_each(
        &reminder,
        &[&format!("\n    request: {}…\n", emoji.repeat(300))],
    );
}

#[test]
fn names_of_places_that_leave_no_room_and_no_works() {
    let places = vec![r#""Lifts & Sons""#; 1_000].join(",");
    let start = Start::answered_with(&format!(
        r#"{{"yours":[],"others":[],"free":[],"notRead":[{places}]}}"#
    ));

    let reminder = start.reminder();

    assert_holds_each(&reminder, &["\n  none that was read\n"]);
    assert!(!reminder.contains("shortened here"), "{reminder}");
    assert_eq!(reminder.matches("Lifts & Sons").count(), 1_000);
    let with_a_work = Start::answered_with(&format!(
        r#"{{"yours":[{HOLDS_MOVE_THE_BUTTON}],"others":[],"free":[],"notRead":[{places}]}}"#
    ));
    assert_holds_each(&with_a_work.reminder(), &["\n  move-the-button\n"]);
}
