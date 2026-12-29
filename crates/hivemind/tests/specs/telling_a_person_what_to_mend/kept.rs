#![cfg(test)]

use std::fs;

use tempfile::TempDir;

use super::{STARTUP, notice_after, said_after};
use crate::holding_work::left_behind::files_in;
use crate::server::Reply;
use crate::session_on_the_record::S;
use crate::telling_a_session_its_works::Start;

#[test]
fn what_a_notice_leaves() {
    let start = Start::of_a_computer_that_takes_no_work();
    let computer = &start.session.computer;
    let temporary = TempDir::new().unwrap();
    fs::write(temporary.path().join("file"), "before").unwrap();
    let hook = || {
        let mut hook = start.hook();
        hook.env("TMPDIR", temporary.path());
        hook
    };
    let files = || [files_in(computer.home()), files_in(temporary.path())];
    let with_a_companion = said_after(STARTUP, &mut hook());
    assert_eq!(with_a_companion.to_the_person, None);
    computer.waits_for_the_end_of_the_round();
    start.session.server.arrivals_since_the_last_look();

    start.is_answered_by(Reply::of(401, ""));
    let before = files();
    notice_after(STARTUP, &mut hook());
    assert_eq!(files(), before);
    assert_eq!(
        start.session.server.arrivals_since_the_last_look(),
        [format!("GET /works?session={S} ")]
    );

    fs::remove_file(computer.key_file()).unwrap();
    let before = files();
    notice_after(STARTUP, &mut hook());
    assert_eq!(files(), before);
    assert_eq!(start.session.server.arrivals_since_the_last_look(), [""; 0]);
}
