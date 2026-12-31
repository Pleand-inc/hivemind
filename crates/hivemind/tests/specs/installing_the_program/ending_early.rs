#![cfg(test)]

use std::fs;
use std::io::{self, BufRead, BufReader};
use std::process::{Command, Stdio};

use crate::computer::Computer;
use crate::installing_the_program::{NOTICES, Origin};

const EARLIER: &str = "0.5.0";
const NEWER: &str = "0.6.0";
const WITH_A_CLOSED_OUTPUT: &str = "exec sh \"$0\" >&-";
const WITH_THE_SIGNAL_IGNORED: &str = "trap '' PIPE; exec sh \"$0\"";
const WITH_THE_SIGNAL: &str = "exec sh \"$0\"";

fn computer_with_the_earlier_version(origin: &Origin) -> Computer {
    let computer = Computer::new();
    origin.installs(EARLIER, &computer);
    computer
}

fn installation_started_by(line: &str, origin: &Origin, computer: &Computer) -> Command {
    let mut shell = Command::new("sh");
    shell
        .args(["-c", line])
        .arg(origin.served(NEWER, "install.sh"));
    origin.is_reached_by(computer, shell)
}

fn assert_that_both_versions_stay(computer: &Computer) {
    assert_eq!(computer.version_at_the_place(), "hivemind 0.6.0\n");
    let mut expected = vec![computer.place()];
    for version in [EARLIER, NEWER] {
        expected.push(computer.folder_of(version).join(NOTICES));
        expected.push(computer.program_of(version));
    }
    let kept: Vec<_> = computer.files_in_local().into_keys().collect();
    assert_eq!(kept, expected);
}

#[test]
fn an_output_that_cannot_be_written() {
    for line in [WITH_A_CLOSED_OUTPUT, WITH_THE_SIGNAL_IGNORED] {
        let origin = Origin::of_each([EARLIER, NEWER]);
        let computer = computer_with_the_earlier_version(&origin);
        let (reader, writer) = io::pipe().unwrap();
        drop(reader);

        let ended = installation_started_by(line, &origin, &computer)
            .stdout(writer)
            .stderr(Stdio::null())
            .status()
            .unwrap();

        assert!(!ended.success(), "{line}");
        assert_that_both_versions_stay(&computer);
    }
}

#[test]
fn a_reader_that_leaves_after_the_first_line() {
    for line in [WITH_THE_SIGNAL_IGNORED, WITH_THE_SIGNAL] {
        let origin = Origin::of_each([EARLIER, NEWER]);
        let computer = computer_with_the_earlier_version(&origin);
        origin.write_the_program(
            "rmdir",
            "while [ ! -e \"$here/left\" ]; do sleep 0.05; done\nexec /bin/rmdir \"$@\"",
        );
        let mut installation = installation_started_by(line, &origin, &computer)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();

        let mut first = String::new();
        BufReader::new(installation.stdout.take().unwrap())
            .read_line(&mut first)
            .unwrap();
        fs::write(origin.path("left"), "").unwrap();

        assert!(first.contains("0.6.0 is installed"), "{first}");
        assert!(!installation.wait().unwrap().success(), "{line}");
        assert_that_both_versions_stay(&computer);
    }
}

#[test]
fn a_signal_right_after_the_new_version_came_into_use() {
    for (signal, status) in [("HUP", 129), ("INT", 130), ("PIPE", 141), ("TERM", 143)] {
        let origin = Origin::of_each([EARLIER, NEWER]);
        let computer = computer_with_the_earlier_version(&origin);
        origin.write_the_program(
            "mv",
            &format!(
                "/bin/mv \"$@\"
for to; do :; done
[ \"$to\" != '{place}' ] || kill -{signal} \"$PPID\"",
                place = computer.place().display()
            ),
        );

        let ran = origin.tries_to_install(NEWER, &computer);

        assert_eq!(ran.output.status.code(), Some(status), "{signal}");
        assert_that_both_versions_stay(&computer);
    }
}
