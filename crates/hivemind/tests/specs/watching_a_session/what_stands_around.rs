#![cfg(test)]

use std::collections::BTreeSet;
use std::fs;
use std::thread;
use std::time::Duration;

use crate::agent::LIST_THE_SESSIONS;
use crate::processes::{children_of, is_running, kill, variables_of};
use crate::quick_watcher::seconds;
use crate::server::{Replies, Reply, heartbeat_of};
use crate::session::Session;
use crate::work::{KEY, W};

const WRITE_DOWN_WHAT_IT_GETS: &str = r#"
echo $$ >> "$here/of-the-list"
{ printf '%s\n' "$@"; env; PATH="$PATH:/usr/sbin" lsof -nP -Fn -a -p $$; } >> "$here/gets"
sleep 0.5"#;

fn children_until_the_end_of(watcher: u32) -> BTreeSet<String> {
    let mut children = BTreeSet::new();
    while is_running(&watcher.to_string()) {
        children.extend(children_of(watcher).lines().map(str::to_owned));
        thread::sleep(Duration::from_millis(20));
    }
    children
}

#[test]
fn what_stands_around_the_watcher() {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::taken()],
    });
    session
        .agent
        .lists_with(&format!("{WRITE_DOWN_WHAT_IT_GETS}\n{LIST_THE_SESSIONS}"));
    let watcher = session.is_watched();
    let process = watcher.process();
    let around_the_watcher = variables_of(&process.to_string()).concat();
    let heartbeat = heartbeat_of(W);

    let children = thread::scope(|scope| {
        let children = scope.spawn(move || children_until_the_end_of(process));
        session.server.arrivals_until(&heartbeat, seconds(75));
        kill(&session.agent.process_of_the_session());
        session.agent.leaves_a_session();
        session.server.arrivals_until(&heartbeat, seconds(85));
        kill(&session.agent.process_of_the_session());
        children.join().unwrap()
    });

    assert_eq!(watcher.ended().status, Some(0));
    let of_the_list = fs::read_to_string(session.agent.folder().join("of-the-list")).unwrap();
    let of_the_list: BTreeSet<_> = of_the_list.lines().map(str::to_owned).collect();
    assert!(!children.is_empty());
    assert!(
        children.is_subset(&of_the_list),
        "{children:?} and {of_the_list:?}"
    );
    assert!(around_the_watcher.contains("HOME="));
    assert!(!around_the_watcher.contains(KEY));
    let gets = session.agent.told("gets");
    for gotten in ["HOME=", "n/dev/null"] {
        assert!(gets.contains(gotten), "{gotten}: {gets}");
    }
    assert!(!gets.contains(KEY));
}
