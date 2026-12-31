#![cfg(test)]

use std::fs;
use std::process::Command;
use std::thread;

use hivemind::process::Process;
use hivemind::record::State;

use super::without_a_path::EACH_THAT_TELLS;
use super::{MOVE_IT, Printed, Tab, list_with, printed_by, the_work_with};
use crate::agent::TestAgent;
use crate::appending::{FREE, HELD, claim_done};
use crate::companions::{OpenSession, companion_on, variables_of_a_hook};
use crate::computer::{Computer, PROGRAM};
use crate::hook_of_claude_code::hook_command_of;
use crate::processes::{LONGEST_WAIT, kill, wait_until};
use crate::runs::{
    Ran, in_the_environment_of_a_test, ran_with, run_on, start, start_with, watcher_on,
};
use crate::server::{Replies, Reply};
use crate::session::Session;
use crate::session_at_a_question::{SessionAtAQuestion, event, event_of_a_call};
use crate::session_on_the_record::{
    APPEND, NOTE_WITH_A_BRANCH, OPEN, RELEASE_WITH_NEXT, refused_with,
};
use crate::terminal::{HOLDER, TestTerminal};
use crate::work::{ANOTHER_WORK, KEY, W};

type Case = fn(&TestTerminal);

fn assert_succeeded(ran: &Ran) {
    assert_eq!(ran.status, Some(0), "{}", ran.errors());
}

fn without_the_folder_of_the_test(tab: &Tab, printed: Printed) -> Printed {
    let folder = tab.start.session.agent.folder().to_str().unwrap();
    Printed {
        output: printed.output.replace(folder, ""),
        ..printed
    }
}

fn printed_by_commands_that_change_no_work_of_the_session(has_a_terminal: bool) -> Vec<Printed> {
    let tab = Tab::of(
        TestTerminal::new(),
        vec![OPEN.done_for("oil-the-lift", "")],
        Reply::of(200, &list_with(&the_work_with(MOVE_IT), "")),
    );
    let computer = &tab.start.session.computer;
    for work in [W, ANOTHER_WORK] {
        computer.told_the_start_of(work, State::Started);
    }
    let pull_request = "https://code.example/ada/engine/pull/12";
    let commands = [
        tab.command(&["add", "oil-the-lift", "--what", "Oil it"]),
        tab.command(&["list"]),
        tab.in_the_tab(hook_command_of(PROGRAM.as_ref(), computer, "show")),
        tab.command(&["show", W]),
        tab.command(&["link", W, pull_request]),
        tab.command(&["complete", W]),
        tab.command(&["fail", ANOTHER_WORK]),
    ];
    let printed = commands
        .into_iter()
        .map(|mut command| {
            if !has_a_terminal {
                command.env_remove(HOLDER);
            }
            without_the_folder_of_the_test(&tab, printed_by(&mut command))
        })
        .collect();
    assert_eq!(tab.terminal.starts(), [""; 0]);
    printed
}

#[test]
fn commands_that_change_no_work_of_the_session() {
    let printed = printed_by_commands_that_change_no_work_of_the_session(true);

    for printed in &printed {
        assert_eq!(printed.status, Some(0), "{printed:?}");
    }
    assert_eq!(
        printed,
        printed_by_commands_that_change_no_work_of_the_session(false)
    );
}

#[test]
fn parts_that_are_appended() {
    for list in [HELD, FREE] {
        let after_the_list = vec![claim_done(""), APPEND.done(), Reply::taken()];
        let tab = Tab::of(TestTerminal::new(), after_the_list, list.reply());

        let printed = printed_by(&mut tab.act(APPEND));

        assert_eq!(printed.status, Some(0), "{printed:?}");
        assert_eq!(tab.terminal.starts(), [""; 0]);
    }
}

fn in_a_tab_of(terminal: &TestTerminal, session: &Process, mut command: Command) -> Command {
    command
        .envs(variables_of_a_hook(session))
        .env(HOLDER, terminal.program());
    command
}

fn hook_and_key_and_list(terminal: &TestTerminal) {
    let computer = Computer::new();
    let open = OpenSession::new();
    for (words, input) in [
        (["hook", "add"], ""),
        (["hook", "remove"], ""),
        (["key", "set"], KEY),
        (["session", "list"], ""),
    ] {
        let mut command = Command::new(PROGRAM);
        command.args(words);
        let command = in_the_environment_of_a_test(&computer, command);
        let mut command = in_a_tab_of(terminal, &open.process, command);
        assert_succeeded(&start_with(input, &mut command).ended());
    }
}

fn companion_of_the_session(terminal: &TestTerminal) {
    let session = Session::that_waits_for_a_work();
    let open = OpenSession::new();
    let companion = companion_on(&session.computer, &open.process);
    let mut companion = in_a_tab_of(terminal, &open.process, companion);
    let mut accompanied = open.accompanied_by(&mut companion);
    session.next_question();

    accompanied.session.ends();

    accompanied.wait_for_the_end_of_the_companion(LONGEST_WAIT);
}

fn watcher_of_a_session(terminal: &TestTerminal) {
    let session = Session::that_lives_with(Replies {
        to_heartbeats: Vec::new(),
        to_others: vec![Reply::taken()],
    });
    let open = OpenSession::new();
    let watcher = watcher_on(&session.computer, W);
    let watcher = start(&mut in_a_tab_of(terminal, &open.process, watcher));
    wait_until("the watcher", || {
        !session.computer.watchers_of(W).is_empty()
    });

    kill(&session.agent.process_of_the_session());

    assert_succeeded(&watcher.ended());
}

fn question_of_a_work(terminal: &TestTerminal) {
    let waiting = SessionAtAQuestion::new();
    let hook_that_runs = |words| {
        let hook = waiting.hook_that_runs(words);
        in_a_tab_of(terminal, &waiting.open.process, hook)
    };
    let asks = start_with(&event(), &mut hook_that_runs(["ask", W]));
    let question = waiting.told_question();
    waiting.session.server.web_says(r#""allow""#, &question);
    assert_succeeded(&asks.ended());

    let call = event_of_a_call("PostToolUse", &event());
    let settles = start_with(&call, &mut hook_that_runs(["settle", W]));
    assert_succeeded(&settles.ended());
}

fn work_that_is_taken(terminal: &TestTerminal) {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::with_w()],
        TestAgent::that_starts_a_session(),
    );
    let open = OpenSession::new();
    let mut run = in_a_tab_of(terminal, &open.process, run_on(&session.computer));
    assert_succeeded(&ran_with(&mut run));
    assert_eq!(session.agent.works_started(), [W]);

    kill(&session.agent.process_of_the_session());

    wait_until("the end of the watcher", || {
        session.computer.watchers_of(W).is_empty()
    });
}

#[test]
fn commands_that_write_no_work_of_the_record() {
    let cases: [Case; 5] = [
        hook_and_key_and_list,
        companion_of_the_session,
        watcher_of_a_session,
        question_of_a_work,
        work_that_is_taken,
    ];
    thread::scope(|scope| {
        for case in cases {
            scope.spawn(move || {
                let terminal = TestTerminal::new();
                case(&terminal);
                assert_eq!(terminal.starts(), [""; 0]);
            });
        }
    });
}

#[test]
fn a_command_of_which_one_request_did_not_do_what_it_asks() {
    for (act, word_at_the_first, word_at_the_second) in [
        (NOTE_WITH_A_BRANCH, "branch-taken", "not-holder"),
        (RELEASE_WITH_NEXT, "not-holder", "handed-over"),
    ] {
        for (replies, count) in [
            (vec![refused_with(word_at_the_first, "")], 1),
            (vec![Reply::of(500, "")], 1),
            (vec![act.done(), refused_with(word_at_the_second, "")], 2),
            (vec![act.done(), Reply::of(500, "")], 2),
        ] {
            let tab = Tab::answered_with(replies);

            assert_eq!(printed_by(&mut tab.act(act)).status, Some(1), "{act:?}");

            assert_eq!(tab.requests().len(), count, "{act:?}");
            assert_eq!(tab.terminal.starts(), [""; 0], "{act:?}");
        }
    }
}

#[test]
fn commands_that_did_not_do_what_they_ask() {
    let replies = [
        refused_with("missing", ""),
        Reply::of(500, ""),
        Reply::closed(),
    ];
    let tab = Tab::answered_with(
        replies
            .iter()
            .flat_map(|reply| vec![reply.clone(); EACH_THAT_TELLS.len()])
            .collect(),
    );
    for _ in replies {
        for act in EACH_THAT_TELLS {
            assert_eq!(printed_by(&mut tab.act(act)).status, Some(1), "{act:?}");
            assert_eq!(tab.requests().len(), 1, "{act:?}");
        }
    }

    for act in EACH_THAT_TELLS {
        let words = act.words_with(&["--no-such-option"]);
        assert_eq!(printed_by(&mut tab.command(&words)).status, Some(2));
    }
    fs::remove_file(tab.start.session.computer.key_file()).unwrap();
    for act in EACH_THAT_TELLS {
        assert_eq!(printed_by(&mut tab.act(act)).status, Some(1), "{act:?}");
    }

    assert_eq!(tab.requests(), [""; 0]);
    assert_eq!(tab.terminal.starts(), [""; 0]);
}
