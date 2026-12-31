#![cfg(test)]

use tempfile::TempDir;

use super::{
    FIRST_LINE, HOLDS_PAINT_THE_DOOR, LET_GO_OF, Start, at_the_time_of_the_scenarios, numbers_of,
};
use crate::runs::{copy_of_hivemind_in, ran_with, shell_on, start_with};
use crate::session_on_the_record::{
    CLAIM, S, SessionOnTheRecord, VARIABLE_OF_THE_SESSION, assert_done, assert_holds_each,
};

fn list_with(yours: &str, free: &str) -> String {
    format!(r#"{{"yours":[{yours}],"others":[],"free":[{free}]}}"#)
}

#[test]
fn a_session_that_is_resumed() {
    let start = Start::answered_with(
        r#"{"yours":[],"others":[
            {"name":"sweep-the-yard","holder":{"session":"0a1b2c3d"}},
            {"name":"air-the-attic","holder":{"session":"0a1b2c3d"}}],
            "free":[
            {"name":"oil-the-lift","wasYours":true},
            {"name":"paint-the-door"},
            {"name":"move-the-button","wasYours":true,"organization":"Lifts & Sons","request":"Move it","next":"Look at the phone"}]}"#,
    );

    let reminder = start.reminder();

    assert_eq!(
        at_the_time_of_the_scenarios(&reminder),
        format!(
            "{FIRST_LINE}
Held by this session:
  none
Let go of when the person left this session, and held by no session now. A claim holds one again:
  hivemind work claim oil-the-lift
  hivemind work claim move-the-button --organization 'Lifts & Sons'
Held by other sessions: 2. Held by no session, beside the ones above: 1. None of these is a work of this session, and `hivemind work list` prints them."
        )
    );
}

#[test]
fn a_work_without_an_organization_beside_one_that_the_session_holds() {
    let start = Start::answered_with(&list_with(
        HOLDS_PAINT_THE_DOOR,
        r#"{"name":"oil-the-lift","wasYours":true,"organization":null}"#,
    ));

    assert_holds_each(
        &start.reminder(),
        &[&format!(
            "\nHeld by this session:\n  paint-the-door\n{LET_GO_OF}  hivemind work claim oil-the-lift --without-organization\n"
        )],
    );
}

fn said_by_a_shell_that_runs(command: &str) -> Vec<String> {
    let session = SessionOnTheRecord::with(vec![CLAIM.done()]);
    let folder = TempDir::new().unwrap();
    copy_of_hivemind_in(folder.path());
    let mut shell = shell_on(&session.computer, command);
    shell
        .env("PATH", folder.path())
        .env(VARIABLE_OF_THE_SESSION, S);
    ran_with(&mut shell);
    session.said()
}

#[test]
fn names_that_a_shell_or_the_command_would_read_otherwise() {
    let start = Start::answered_with(&list_with(
        "",
        r#"{"name":"oil-the-lift","wasYours":true,"organization":"Ada's $HOME"},{"name":"-a","wasYours":true,"organization":"Acme"}"#,
    ));

    let reminder = start.reminder();

    let first = r"hivemind work claim oil-the-lift --organization 'Ada'\''s $HOME'";
    let second = "hivemind work claim --organization Acme -- -a";
    assert_holds_each(
        &reminder,
        &[&format!("\n{LET_GO_OF}  {first}\n  {second}\n")],
    );
    for (command, name, organization) in [
        (first, "oil-the-lift", "Ada%27s%20%24HOME"),
        (second, "-a", "Acme"),
    ] {
        assert_eq!(
            said_by_a_shell_that_runs(command),
            [format!(
                "PUT /works/{name}/holders/{S}?organization={organization} {{}}"
            )]
        );
    }
}

#[test]
fn nothing_was_let_go_of() {
    let start = Start::answered_with(&list_with(
        "",
        r#"{"name":"oil-the-lift","wasYours":false},{"name":"paint-the-door","wasYours":null},{"name":"air-the-attic"}"#,
    ));

    let reminder = start.reminder();

    assert_holds_each(&reminder, &[&numbers_of(0, 3)]);
    for part in ["Let go of", "hivemind work claim"] {
        assert!(!reminder.contains(part), "{reminder}");
    }
}

fn assert_sends_no_claim_for(free: &str) {
    let start = Start::answered_with(&list_with("", free));

    for source in ["resume", "startup", "compact"] {
        let input = format!(r#"{{"hook_event_name":"SessionStart","source":"{source}"}}"#);
        assert_done(&start_with(&input, &mut start.hook()).ended());
    }

    let asked = format!("GET /works?session={S} ");
    assert_eq!(start.said(), [(); 3].map(|()| asked.clone()));
}

#[test]
fn a_start_after_a_leaving() {
    assert_sends_no_claim_for(r#"{"name":"oil-the-lift","wasYours":true}"#);
}

#[test]
fn a_start_while_a_work_waits_for_the_person() {
    assert_sends_no_claim_for(r#"{"name":"oil-the-lift","forYou":true}"#);
}
