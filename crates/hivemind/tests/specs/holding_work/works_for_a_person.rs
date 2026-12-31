#![cfg(test)]

use crate::runs::ran_with;
use crate::server::Reply;
use crate::session_on_the_record::{
    SessionOnTheRecord, assert_done, command_in_no_session, listed,
};

const FOR_THE_PERSON: &str = "For the person of this computer, and held by no session:";
const OPENED: &str = "Opened by this session for a person:";

fn assert_prints(answer: &str, output: &str) {
    let ran = listed(answer);

    assert_done(&ran);
    assert_eq!(ran.output, output);
}

#[test]
fn two_works_for_the_person() {
    assert_prints(
        r#"{"yours":[{"name":"move-the-button"}],"others":[],"free":[
            {"name":"sweep-the-hall"},
            {"name":"oil-the-lift","forYou":true,"opener":{"session":"0a1b2c3d","computer":"ada-laptop","person":"Ada Park"},"for":"Ben Lee","request":"It squeaks, oil it"},
            {"name":"air-the-attic","forYou":true,"opener":{"session":"0a1b2c3d"}}]}"#,
        r"Held by this session:
  move-the-button
For the person of this computer, and held by no session:
  oil-the-lift
    opener: 0a1b2c3d of Ada Park on ada-laptop
    for: Ben Lee
    request: It squeaks, oil it
  air-the-attic
    opener: 0a1b2c3d
Held by other sessions:
  none
Held by no session:
  sweep-the-hall
",
    );
}

#[test]
fn a_person_at_a_terminal_that_is_in_no_session() {
    let session = SessionOnTheRecord::with(vec![Reply::of(
        200,
        r#"{"yours":[],"others":[],"free":[{"name":"oil-the-lift","forYou":true}]}"#,
    )]);

    let ran = ran_with(&mut command_in_no_session(&session.computer, ["list"]));

    assert_done(&ran);
    assert_eq!(
        ran.output,
        format!(
            "Held by this session:\n  none\n{FOR_THE_PERSON}\n  oil-the-lift\nHeld by other sessions:\n  none\nHeld by no session:\n  none\n"
        )
    );
}

#[test]
fn a_place_that_was_not_read_beside_a_work_for_the_person() {
    let group = format!("{FOR_THE_PERSON}\n  oil-the-lift\n");
    for (free, group) in [
        (r#"{"name":"oil-the-lift","forYou":true}"#, group.as_str()),
        ("", ""),
    ] {
        let ran = listed(&format!(
            r#"{{"yours":[],"others":[],"free":[{free}],"notRead":["Acme"]}}"#
        ));

        assert_eq!(ran.status, Some(1), "{}", ran.errors());
        assert_eq!(
            ran.output,
            format!(
                "Held by this session:\n  none that was read\n{group}Held by other sessions:\n  none that was read\nHeld by no session:\n  none that was read\n"
            )
        );
    }
}

#[test]
fn a_work_in_each_state() {
    assert_prints(
        r#"{"yours":[],
            "others":[{"name":"oil-the-lift","youOpened":true,"holder":{"session":"9f8e7d6c","person":"Ben Lee"},"opener":{"session":"f06b9564"},"for":"Ben Lee","request":"Oil it, and tell me","parts":[{"text":"Oil it","done":true},{"text":"Tell me","done":false}],"progress":"Oiled at noon"}],
            "free":[{"name":"air-the-attic","youOpened":true,"forYou":true,"opener":{"session":"f06b9564"},"for":"Ada Park","organization":"Acme"}],
            "done":[{"name":"sweep-the-hall","opener":{"session":"f06b9564"},"for":"Ben Lee","request":"Sweep it","progress":"Swept"}]}"#,
        r"Held by this session:
  none
Opened by this session for a person:
  oil-the-lift
    holder: 9f8e7d6c of Ben Lee
    for: Ben Lee
    request: Oil it, and tell me
    part 1, done: Oil it
    part 2, not done: Tell me
    progress: Oiled at noon
  air-the-attic
    organization: Acme
    held by no session
    for: Ada Park
  sweep-the-hall
    done
    for: Ben Lee
    request: Sweep it
    progress: Swept
Held by other sessions:
  none
Held by no session:
  none
",
    );
}

#[test]
fn two_works_of_each_state() {
    assert_prints(
        r#"{"yours":[],
            "others":[{"name":"sweep-the-hall","youOpened":true,"holder":{"session":"9f8e7d6c"}},{"name":"paint-the-door","youOpened":true,"holder":{"session":"9f8e7d6c"}}],
            "free":[{"name":"oil-the-lift","youOpened":true},{"name":"air-the-attic","youOpened":true}],
            "done":[{"name":"wash-the-stairs"},{"name":"move-the-button"}]}"#,
        r"Held by this session:
  none
Opened by this session for a person:
  sweep-the-hall
    holder: 9f8e7d6c
  paint-the-door
    holder: 9f8e7d6c
  oil-the-lift
    held by no session
  air-the-attic
    held by no session
  wash-the-stairs
    done
  move-the-button
    done
Held by other sessions:
  none
Held by no session:
  none
",
    );
}

#[test]
fn works_of_both_groups() {
    assert_prints(
        r#"{"yours":[],"others":[],"free":[{"name":"oil-the-lift","youOpened":true},{"name":"air-the-attic","forYou":true}]}"#,
        &format!(
            "Held by this session:\n  none\n{FOR_THE_PERSON}\n  air-the-attic\n{OPENED}\n  oil-the-lift\n    held by no session\nHeld by other sessions:\n  none\nHeld by no session:\n  none\n"
        ),
    );
}

#[test]
fn a_server_that_knows_no_work_for_a_person() {
    for (values, done) in [
        ("", ""),
        (
            r#","opener":null,"for":null,"forYou":null,"youOpened":null"#,
            r#","done":null"#,
        ),
        (r#","forYou":false,"youOpened":false"#, r#","done":[]"#),
    ] {
        assert_prints(
            &format!(
                r#"{{"yours":[{{"name":"move-the-button"{values}}}],"others":[{{"name":"paint-the-door","holder":{{"session":"0a1b2c3d"}}{values}}}],"free":[{{"name":"oil-the-lift"{values}}}]{done}}}"#
            ),
            "Held by this session:\n  move-the-button\nHeld by other sessions:\n  paint-the-door\n    holder: 0a1b2c3d\nHeld by no session:\n  oil-the-lift\n",
        );
    }
}
