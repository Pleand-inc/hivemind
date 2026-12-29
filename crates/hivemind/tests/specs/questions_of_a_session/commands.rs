#![cfg(test)]

use crate::computer::{Computer, PROGRAM, output_with, text_of};
use crate::work::W;

const MORE_THAN_A_PIPE_HOLDS: usize = 1_000_000;

#[test]
fn a_command_of_a_hook_reads_its_event_and_decides_nothing() {
    for act in ["ask", "settle"] {
        let computer = Computer::new();
        let mut command = computer.at_home(PROGRAM);

        let output = output_with(
            command.args(["question", act, W]),
            &vec![b' '; MORE_THAN_A_PIPE_HOLDS],
        );

        assert_eq!(text_of(&output), "", "{act}");
        assert_eq!(output.status.code(), Some(0), "{act}");
    }
}
