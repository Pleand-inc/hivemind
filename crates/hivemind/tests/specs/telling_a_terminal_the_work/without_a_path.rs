#![cfg(test)]

use std::fs;
use std::process::Command;
use std::time::{Duration, Instant};

use super::{MOVE_IT, Tab, list_with, printed_by, the_work_with};
use crate::runs::PATH;
use crate::server::Reply;
use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, NOTE, RELEASE, REQUEST, START, TICK, UNTICK,
};
use crate::terminal::{HOLDER, TestTerminal, put_the_program_into, starts_in};

pub const EACH_THAT_TELLS: [Act; 8] =
    [START, CLAIM, REQUEST, TICK, UNTICK, NOTE, RELEASE, COMPLETE];

fn each_teller(tab: &Tab) -> Vec<Command> {
    EACH_THAT_TELLS
        .iter()
        .map(|act| tab.act(*act))
        .chain([tab.hook()])
        .collect()
}

#[test]
fn no_path_and_paths_that_are_not_absolute() {
    let path_of_a_folder = "folder/P";
    for value in [
        None,
        Some(""),
        Some("P"),
        Some("./P"),
        Some(path_of_a_folder),
    ] {
        let list = list_with(&the_work_with(MOVE_IT), "");
        let replies = EACH_THAT_TELLS
            .iter()
            .flat_map(|act| [act.done(), act.done()]);
        let tab = Tab::of(
            TestTerminal::new(),
            replies.collect(),
            Reply::of(200, &list),
        );
        let here = tab.terminal.folder();
        let below = here.join("folder");
        fs::create_dir(&below).unwrap();
        put_the_program_into(&below, "P", "cat > /dev/null");

        for (mut with_a_path, mut without) in each_teller(&tab).into_iter().zip(each_teller(&tab)) {
            let told_before = tab.terminal.starts();
            let printed = printed_by(&mut with_a_path);
            let requests = tab.requests();
            let told = tab.terminal.starts();
            assert_eq!(told.len(), told_before.len() + 1);

            without
                .current_dir(here)
                .env("PATH", format!("{}:{PATH}", here.display()))
                .env_remove(HOLDER);
            if let Some(value) = value {
                without.env(HOLDER, value);
            }
            let printed_without = printed_by(&mut without);
            let ended = Instant::now();

            assert_eq!(printed_without, printed);
            let arrivals = tab.start.session.server.arrivals_within(Duration::ZERO);
            let answered = arrivals.last().unwrap().at;
            assert!(ended - answered < Duration::from_secs(1), "{value:?}");
            let said: Vec<_> = arrivals.into_iter().map(|arrival| arrival.said).collect();
            assert_eq!(said, requests);
            assert_eq!(tab.terminal.starts(), told, "{value:?}");
            assert_eq!(starts_in(&below), [""; 0], "{value:?}");
        }
    }
}
