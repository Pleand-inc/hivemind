#![cfg(test)]

use std::time::Duration;

use super::failed::with_a_long_request;
use super::{Tab, assert_done, printed_and_lasted};
use crate::processes::is_running;
use crate::terminal::{HOLDER, NEVER_ENDS, TestTerminal};

const LIMIT: Duration = Duration::from_secs(1);
const LONGEST: Duration = Duration::from_secs(2);
const LEAVES_A_PROCESS_WITH_ITS_INPUT: &str = r#"
exec 3<&0
sleep 5 <&3 > /dev/null 2>&1 &
echo $! >> "$here/left""#;

#[test]
fn a_program_that_ends_in_time() {
    for number in 0..2 {
        let tab = Tab::on_the_work(TestTerminal::whose_program_does(
            "cat > /dev/null\nsleep 0.5\necho yes > \"$here/ended\"",
        ));

        assert_done(&mut tab.the_command_and_the_hook()[number]);

        assert_eq!(tab.terminal.kept("ended"), "yes\n");
    }
}

fn assert_is_ended_after_the_limit(tab: &Tab, number: usize) {
    let printed = assert_done(tab.the_command_and_the_hook()[number].env_remove(HOLDER));

    let lasted = printed_and_lasted(&mut tab.the_command_and_the_hook()[number]);

    let since_the_start = tab.terminal.time_since_the_only_start();
    assert!(since_the_start < LONGEST, "{since_the_start:?}");
    assert!(lasted.time >= LIMIT, "{:?}", lasted.time);
    assert_eq!(lasted.printed, printed);
    assert!(!is_running(&tab.terminal.starts().concat()));
}

#[test]
fn a_program_that_does_not_end() {
    for number in 0..2 {
        let after_it_read = TestTerminal::whose_program_does(NEVER_ENDS);
        assert_is_ended_after_the_limit(&Tab::on_the_work(after_it_read), number);

        let that_does_not_read = TestTerminal::whose_program_does("trap '' 1 2 15\nexec sleep 20");
        assert_is_ended_after_the_limit(&with_a_long_request(that_does_not_read), number);
    }
}

#[test]
fn a_process_that_the_program_leaves_behind() {
    for number in 0..2 {
        for end in ["exit", "exec sleep 20"] {
            let tab = with_a_long_request(TestTerminal::whose_program_does(&format!(
                "{LEAVES_A_PROCESS_WITH_ITS_INPUT}\n{end}"
            )));

            assert_done(&mut tab.the_command_and_the_hook()[number]);

            let since_the_start = tab.terminal.time_since_the_only_start();
            assert!(since_the_start < LONGEST, "{end}: {since_the_start:?}");
            assert!(is_running(tab.terminal.kept("left").trim()), "{end}");
        }
    }
}
