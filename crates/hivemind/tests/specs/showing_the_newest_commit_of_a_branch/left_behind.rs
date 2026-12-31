#![cfg(test)]

use std::fs;

use tempfile::TempDir;

use super::{C, DEVELOP, showing_with, with_the_commit};
use crate::holding_work::left_behind::files_in;
use crate::processes::processes_with_the_file;
use crate::runs::{copy_of_hivemind_in, ran_with};
use crate::server::Reply;
use crate::session_on_the_record::SessionOnTheRecord;
use crate::work::KEY;

#[test]
fn each_way_in_which_the_command_ends() {
    let folder_that_no_test_reads = TempDir::new().unwrap();
    let hivemind = copy_of_hivemind_in(folder_that_no_test_reads.path());
    for (session, status) in [
        (SessionOnTheRecord::with(vec![with_the_commit(C)]), 0),
        (SessionOnTheRecord::with(vec![Reply::of(404, KEY)]), 1),
        (SessionOnTheRecord::with(vec![Reply::of(401, KEY)]), 1),
        (SessionOnTheRecord::that_reaches_no_server(), 1),
    ] {
        let around = TempDir::new().unwrap();
        let [folder, temporary] = ["folder", "temporary"].map(|name| around.path().join(name));
        for folder in [&folder, &temporary] {
            fs::create_dir(folder).unwrap();
            fs::write(folder.join("file"), "before").unwrap();
        }
        let files = || [files_in(session.computer.home()), files_in(around.path())];
        let before = files();

        let ran = ran_with(
            showing_with(&hivemind, &session.computer, &DEVELOP)
                .current_dir(&folder)
                .env("TMPDIR", &temporary),
        );

        assert_eq!(ran.status, Some(status), "{}", ran.errors());
        assert_eq!(processes_with_the_file(&hivemind), [""; 0]);
        assert_eq!(files(), before);
        assert!(!ran.output.contains(KEY), "{}", ran.output);
        assert!(!ran.errors().contains(KEY), "{}", ran.errors());
    }
}
