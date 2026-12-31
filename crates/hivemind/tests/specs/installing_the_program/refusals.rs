#![cfg(test)]

use std::fs;
use std::path::Path;

use crate::agent::write_a_program;
use crate::computer::{Computer, give};
use crate::installing_the_program::{
    AMD64, NOTICES, Origin, SUMS, names_in, notices_of, pack_into, program_that_says,
};

const FIRST: &str = "0.0.9";
const EARLIER: &str = "0.1.0";
const VERSION: &str = "0.2.0";
const TAR_THAT_TELLS_ITS_FOLDER: &str = r#"
previous=
for word; do
  [ "$previous" = -C ] && echo "$word" >> "$here/unpacked-into"
  previous=$word
done
exec /usr/bin/tar "$@""#;

struct Fault {
    of: &'static str,
    says: [&'static str; 2],
    happens: fn(&Origin),
}

struct ClosedFolder {
    of: &'static str,
    named: &'static str,
    comes_to_be: fn(&Computer),
}

fn packs(origin: &Origin, fill: fn(&Path)) {
    pack_into(&origin.served(VERSION, AMD64), fill);
    origin.writes_the_checksums_of(VERSION);
}

fn installs_the_earlier_version(computer: &Computer) {
    Origin::of(EARLIER).installs(EARLIER, computer);
}

const FAULTS: [Fault; 10] = [
    Fault {
        of: "no archive",
        says: [AMD64, "download"],
        happens: |origin| fs::remove_file(origin.served(VERSION, AMD64)).unwrap(),
    },
    Fault {
        of: "no checksums",
        says: [SUMS, "download"],
        happens: |origin| fs::remove_file(origin.served(VERSION, SUMS)).unwrap(),
    },
    Fault {
        of: "an archive that breaks off",
        says: [AMD64, "download"],
        happens: |origin| origin.breaks_off(VERSION, AMD64),
    },
    Fault {
        of: "checksums that break off",
        says: [SUMS, "download"],
        happens: |origin| origin.breaks_off(VERSION, SUMS),
    },
    Fault {
        of: "another byte",
        says: [AMD64, "checksum"],
        happens: |origin| origin.changes_a_byte_of(VERSION, AMD64),
    },
    Fault {
        of: "no line for the archive",
        says: [SUMS, "no line"],
        happens: |origin| {
            let sums = origin.served(VERSION, SUMS);
            let text = fs::read_to_string(&sums).unwrap();
            let (of_the_archive, rest) = text.split_once('\n').unwrap();
            assert!(of_the_archive.ends_with(AMD64));
            fs::write(sums, rest).unwrap();
        },
    },
    Fault {
        of: "no archive in the file",
        says: [AMD64, "cannot be unpacked"],
        happens: |origin| {
            fs::write(origin.served(VERSION, AMD64), "no archive").unwrap();
            origin.writes_the_checksums_of(VERSION);
        },
    },
    Fault {
        of: "an archive without the program",
        says: ["hivemind is missing", AMD64],
        happens: |origin| {
            packs(origin, |folder| {
                fs::write(folder.join(NOTICES), notices_of(VERSION)).unwrap();
            });
        },
    },
    Fault {
        of: "an archive without the notices",
        says: ["THIRD-PARTY-NOTICES.txt is missing", AMD64],
        happens: |origin| {
            packs(origin, |folder| {
                write_a_program(&folder.join("hivemind"), &program_that_says(VERSION));
            });
        },
    },
    Fault {
        of: "a program of another version",
        says: ["hivemind 0.3.0", "another version"],
        happens: |origin| {
            packs(origin, |folder| {
                write_a_program(&folder.join("hivemind"), &program_that_says("0.3.0"));
                fs::write(folder.join(NOTICES), notices_of(VERSION)).unwrap();
            });
        },
    },
];

const CLOSED_FOLDERS: [ClosedFolder; 4] = [
    ClosedFolder {
        of: ".local/bin",
        named: ".local/bin",
        comes_to_be: installs_the_earlier_version,
    },
    ClosedFolder {
        of: ".local/share/hivemind/versions",
        named: ".local/share/hivemind/versions",
        comes_to_be: installs_the_earlier_version,
    },
    ClosedFolder {
        of: ".local/share",
        named: ".local/share/hivemind",
        comes_to_be: |computer| {
            fs::create_dir_all(computer.folder_of_the_place()).unwrap();
            write_a_program(&computer.place(), &program_that_says(EARLIER));
            fs::create_dir(computer.local().join("share")).unwrap();
        },
    },
    ClosedFolder {
        of: ".local",
        named: ".local/bin",
        comes_to_be: |computer| fs::create_dir(computer.local()).unwrap(),
    },
];

fn refusal_of_a_program_that(starts: &str, computer: &Computer) -> String {
    let origin = Origin::new();
    origin.releases(VERSION, &format!("#!/bin/sh\n{starts}"));
    origin.tries_to_install(VERSION, computer).refusal()
}

#[test]
fn macos() {
    let origin = Origin::of(VERSION);
    origin.is_asked_by_macos("10.15.7", "x86_64");
    let computer = Computer::new();

    let refusal = origin.tries_to_install(VERSION, &computer).refusal();

    for part in ["10.15.7", "needs macOS 11.0 or a newer one"] {
        assert!(refusal.contains(part), "{refusal}");
    }
    assert_eq!(origin.asked(), "");
    assert!(!computer.local().exists());
    for version in ["11.0", "26.0"] {
        origin.is_asked_by_macos(version, "x86_64");
        origin.installs(VERSION, &Computer::new());
    }
}

#[test]
fn another_system_and_another_processor() {
    for (system, processor, named) in [
        ("FreeBSD", "x86_64", "FreeBSD"),
        ("Linux", "riscv64", "riscv64"),
    ] {
        let origin = Origin::of(VERSION);
        origin.is_asked_by(system, processor);
        let computer = Computer::new();

        let refusal = origin.tries_to_install(VERSION, &computer).refusal();

        assert!(refusal.contains(named), "{refusal}");
        assert_eq!(origin.asked(), "", "{named}");
        assert!(!computer.local().exists(), "{named}");
    }
}

#[test]
fn what_cannot_be_used() {
    for fault in FAULTS {
        let origin = Origin::of_each([FIRST, EARLIER, VERSION]);
        let computer = Computer::new();
        origin.installs(FIRST, &computer);
        origin.installs(EARLIER, &computer);
        let before = computer.local_as_it_is();
        assert_eq!(computer.files_in_local().len(), 5);
        (fault.happens)(&origin);

        let refusal = origin.tries_to_install(VERSION, &computer).refusal();

        for part in fault.says {
            assert!(refusal.contains(part), "{}: {refusal}", fault.of);
        }
        assert_eq!(computer.local_as_it_is(), before, "{}", fault.of);
        assert_eq!(names_in(&origin.path("temporary")), [""; 0], "{}", fault.of);
    }
}

#[test]
fn a_damaged_version_that_cannot_be_put_right() {
    let origin = Origin::of_each([EARLIER, VERSION]);
    let computer = Computer::new();
    origin.installs(VERSION, &computer);
    origin.installs(EARLIER, &computer);
    fs::remove_file(computer.program_of(VERSION)).unwrap();
    let before = computer.local_as_it_is();
    fs::remove_file(origin.served(VERSION, AMD64)).unwrap();

    origin.tries_to_install(VERSION, &computer).refusal();

    assert_eq!(computer.local_as_it_is(), before);
}

#[test]
fn a_try_that_failed_takes_the_folders_that_it_made_away() {
    let origin = Origin::of(VERSION);
    fs::remove_file(origin.served(VERSION, AMD64)).unwrap();
    let computer = Computer::new();
    let share = computer.local().join("share");
    fs::create_dir_all(&share).unwrap();

    origin.tries_to_install(VERSION, &computer).refusal();

    assert_eq!(names_in(&computer.local()), ["share"]);
    assert_eq!(names_in(&share), [""; 0]);
}

#[test]
fn a_folder_that_cannot_be_written() {
    for closed in CLOSED_FOLDERS {
        let origin = Origin::of(VERSION);
        let computer = Computer::new();
        (closed.comes_to_be)(&computer);
        let folder = computer.home().join(closed.of);
        give(&folder, 0o500);
        let before = computer.local_as_it_is();

        let tried = origin.tries_to_install(VERSION, &computer);

        let after = computer.local_as_it_is();
        give(&folder, 0o755);
        let refusal = tried.refusal();
        let named = computer.home().join(closed.named);
        let expected = format!("the folder {} cannot be", named.display());
        assert!(refusal.contains(&expected), "{}: {refusal}", closed.of);
        assert_eq!(after, before, "{}", closed.of);
        assert_eq!(origin.asked(), "", "{}", closed.of);
    }
}

#[test]
fn the_folder_of_the_try() {
    let origin = Origin::new();
    let started = origin.path("started");
    origin.releases(
        VERSION,
        &format!(
            "#!/bin/sh\necho \"$0\" >> '{}'\necho 'hivemind {VERSION}'",
            started.display()
        ),
    );
    origin.write_the_program("tar", TAR_THAT_TELLS_ITS_FOLDER);
    let computer = Computer::new();

    origin.installs(VERSION, &computer);

    for file in [started, origin.path("unpacked-into")] {
        let told = fs::read_to_string(file).unwrap();
        assert_eq!(told.lines().count(), 1, "{told}");
        assert!(
            Path::new(told.trim_end()).starts_with(computer.own_folder_of_the_program()),
            "{told}"
        );
    }
}

#[test]
fn an_older_c_library() {
    let computer = Computer::new();
    let said = "version `GLIBC_2.39' not found";

    let refusal =
        refusal_of_a_program_that(&format!("cat >&2 <<'END'\n{said}\nEND\nexit 1"), &computer);

    for part in [said, "C library of Ubuntu 24.04"] {
        assert!(refusal.contains(part), "{refusal}");
    }
    assert!(!computer.local().exists());
}

#[test]
fn a_program_that_does_not_start_for_another_reason() {
    let computer = Computer::new();

    let refusal = refusal_of_a_program_that("echo 'Permission denied' >&2; exit 126", &computer);

    assert!(refusal.contains("Permission denied"), "{refusal}");
    assert!(!refusal.contains("C library"), "{refusal}");
    assert!(!computer.local().exists());
}

#[test]
fn an_archive_that_differs_is_not_run() {
    let origin = Origin::new();
    let mark = origin.path("mark");
    let program = format!(
        "#!/bin/sh\n: > '{}'\necho 'hivemind {VERSION}'",
        mark.display()
    );
    origin.releases(VERSION, &program);
    let sums = origin.served(VERSION, SUMS);
    let of_another_archive = fs::read_to_string(&sums).unwrap();
    origin.releases(VERSION, &format!("{program}\n:"));
    fs::write(sums, of_another_archive).unwrap();

    let refusal = origin.tries_to_install(VERSION, &Computer::new()).refusal();

    assert!(refusal.contains("checksum"), "{refusal}");
    assert!(!mark.exists());
}
