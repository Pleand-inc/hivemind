#![cfg(test)]

use crate::computer::{Computer, PROGRAM, output_with, text_of};
use crate::work::W;

const MORE_THAN_A_PIPE_HOLDS: usize = 1_000_000;

#[test]
fn the_command_after_a_call_reads_its_event_and_decides_nothing() {
    let computer = Computer::new();
    let mut command = computer.at_home(PROGRAM);

    let output = output_with(
        command.args(["question", "settle", W]),
        &vec![b' '; MORE_THAN_A_PIPE_HOLDS],
    );

    assert_eq!(text_of(&output), "");
    assert_eq!(output.status.code(), Some(0));
}
