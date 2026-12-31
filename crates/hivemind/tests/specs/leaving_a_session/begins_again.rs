#![cfg(test)]

use hivemind::ended_sessions;
use hivemind::identifier::Identifier;

use crate::bridges::{
    ArchivedSession, T, assert_has_no_note_of_an_end, assert_lets_go_of_t, hook_of_t,
    names_of_the_notes_of_ends, opened_through_a_bridge, without_works_answered,
};
use crate::companions::{OpenSession, hook_on};
use crate::following_a_cleared_session::beginning_with;
use crate::hook_of_claude_code::assert_done;
use crate::runs::ran_with;
use crate::server::Reply;

#[test]
fn a_session_that_comes_back_at_once() {
    let mut archived = ArchivedSession::before_its_end(without_works_answered(Vec::new()));
    archived
        .session
        .server
        .answers_each_list_with(Reply::silence());
    let again = opened_through_a_bridge();
    let mut hook = hook_of_t(&archived.session.computer, &again.process);

    archived.ends_with_other();
    assert_done(&ran_with(&mut hook));

    assert_eq!(
        archived.leavings_until_the_companion_ended(),
        Vec::<String>::new()
    );
}

#[test]
fn another_session_begins() {
    let mut archived = ArchivedSession::before_its_end(without_works_answered(Vec::new()));
    let another = OpenSession::new();
    let mut hook = hook_on(&archived.session.computer, &another.process);

    archived.ends_with_other();
    assert_done(&ran_with(&mut hook));

    assert_lets_go_of_t(&archived.leavings_until_the_companion_ended());
}

#[test]
fn whatever_brought_the_start() {
    let session = without_works_answered(Vec::new());
    let computer = &session.computer;
    let ended = [OpenSession::new(), OpenSession::new()].map(|open| open.process.clone());
    let again = opened_through_a_bridge();
    let sources = [
        "startup",
        "resume",
        "clear",
        "compact",
        "fork",
        "a-later-word",
    ]
    .map(|source| format!(r#","source":"{source}""#));

    for source in sources.iter().map(String::as_str).chain([""]) {
        for process in &ended {
            ended_sessions::keep(&computer.own(), process, &Identifier::of(T).unwrap()).unwrap();
        }
        assert_eq!(names_of_the_notes_of_ends(computer).len(), 2);

        beginning_with(source, T, &mut hook_of_t(computer, &again.process)).ended();

        assert_has_no_note_of_an_end(computer);
    }
}
