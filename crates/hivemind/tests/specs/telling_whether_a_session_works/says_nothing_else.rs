#![cfg(test)]

use std::process::Command;

use crate::session_on_the_record::{NAME, S};
use crate::signs_of_a_session::{ASKING, IDLE, ListedSession, listed_with, sign_of};
use crate::work::KEY;

const WRITE_DOWN_WHAT_IT_GETS: &str = r#"
{ printf '%s\n' "$@"; env; PATH="$PATH:/usr/sbin" lsof -nP -Fn -a -p $$; } > "$here/gets"
cat "$here/listed""#;

#[test]
fn what_the_program_of_the_list_gets() {
    let listed = ListedSession::new();
    listed.session.agent.lists_with(WRITE_DOWN_WHAT_IT_GETS);
    let signs = listed.gets_a_quick_companion();

    assert_eq!(signs.session.server.next_arrival(), sign_of(S, IDLE));

    let gets = signs.session.agent.told("gets");
    let key_file = signs.session.computer.key_file();
    assert!(gets.contains("HOME="), "{gets}");
    assert!(gets.contains("n/dev/null"), "{gets}");
    assert!(!gets.contains(KEY), "{gets}");
    assert!(!gets.contains(key_file.to_str().unwrap()), "{gets}");
}

fn said_by_the_system(program: &str, argument: &str) -> String {
    let output = Command::new(program).arg(argument).output().unwrap();
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn a_list_that_says_more() {
    let mut signs = ListedSession::new().timed();
    let process = &signs.window.open.process;
    let number = process.number.to_string();
    let entry = listed_with(
        r#","name":"Move the button","cwd":"/Users/ada/engine","status":"waiting","waitingFor":"permission prompt""#,
        S,
        process,
    );
    signs.session.agent.keeps_as_the_list(&[entry]);

    assert_eq!(signs.says_at(0), [sign_of(S, ASKING)]);

    let seen = signs.session.server.seen();
    let [sign] = &seen.requests[..] else {
        panic!("{seen:?}")
    };
    let names: Vec<_> = sign.headers.iter().map(|(name, _)| &**name).collect();
    assert!(!names.contains(&"date"), "{names:?}");
    let own_version = env!("CARGO_PKG_VERSION");
    let of_the_system = said_by_the_system("uname", "-r");
    let of_the_computer = said_by_the_system("uname", "-n");
    let of_the_account = said_by_the_system("id", "-un");
    for (name, value) in &sign.headers {
        if name == "host" {
            assert_eq!(value.split(':').next(), Some("127.0.0.1"));
            continue;
        }
        for unsaid in [
            "Move the button",
            "/Users/ada/engine",
            "permission prompt",
            NAME,
            &number,
            own_version,
            &of_the_system,
            &of_the_computer,
            &of_the_account,
        ] {
            assert!(!value.contains(unsaid), "{unsaid} in {name}: {value}");
        }
        assert!(name == "authorization" || !value.contains(KEY), "{value}");
    }
}
