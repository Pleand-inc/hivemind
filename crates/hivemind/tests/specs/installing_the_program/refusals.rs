#![cfg(test)]

use std::fs;
use std::path::Path;

use crate::agent::write_a_program;
use crate::computer::{Computer, give};
use crate::installing_the_program::{
    AMD64, NOTICES, Origin, SUMS, notices_of, pack_into, program_that_says,
};

const EARLIER: &str = "0.1.0";
const VERSION: &str = "0.2.0";

struct Fault {
    of: &'static str,
    says: [&'static str; 2],
    happens: fn(&Origin),
}

fn breaks_off(file: &str, origin: &Origin) {
    let served = origin.served(VERSION, file);
    let bytes = fs::read(&served).unwrap();
    let half = &bytes[..bytes.len() / 2];
    fs::write(served.with_file_name(format!("{file}.broken-off")), half).unwrap();
}

fn packs(origin: &Origin, fill: fn(&Path)) {
    pack_into(&origin.served(VERSION, AMD64), fill);
    origin.writes_the_checksums_of(VERSION);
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
        happens: |origin| breaks_off(AMD64, origin),
    },
    Fault {
        of: "checksums that break off",
        says: [SUMS, "download"],
        happens: |origin| breaks_off(SUMS, origin),
    },
    Fault {
        of: "another byte",
        says: [AMD64, "checksum"],
        happens: |origin| {
            let archive = origin.served(VERSION, AMD64);
            let mut bytes = fs::read(&archive).unwrap();
            *bytes.last_mut().unwrap() ^= 1;
            fs::write(archive, bytes).unwrap();
        },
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

fn refusal_of_a_program_that(starts: &str, computer: &Computer) -> String {
    let origin = Origin::new();
    origin.releases(VERSION, &format!("#!/bin/sh\n{starts}"));
    origin.tries_to_install(VERSION, computer).refusal()
}

#[test]
fn macos() {
    let origin = Origin::of(VERSION);
    origin.is_asked_by("Darwin", "arm64");
    let computer = Computer::new();

    let refusal = origin.tries_to_install(VERSION, &computer).refusal();

    for part in ["macOS", "hivemind-macos.pkg"] {
        assert!(refusal.contains(part), "{refusal}");
    }
    assert_eq!(origin.asked(), "");
    assert!(!computer.local().exists());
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
        let origin = Origin::of(EARLIER);
        origin.releases(VERSION, &program_that_says(VERSION));
        let computer = Computer::new();
        origin.installs(EARLIER, &computer);
        let before = computer.files_in_local();
        assert_eq!(before.len(), 2);
        (fault.happens)(&origin);

        let refusal = origin.tries_to_install(VERSION, &computer).refusal();

        for part in fault.says {
            assert!(refusal.contains(part), "{}: {refusal}", fault.of);
        }
        assert_eq!(computer.files_in_local(), before, "{}", fault.of);
        let temporary = fs::read_dir(origin.path("temporary")).unwrap();
        assert_eq!(temporary.count(), 0, "{}", fault.of);
    }
}

#[test]
fn a_try_that_failed_takes_the_folders_that_it_made_away() {
    let origin = Origin::of(VERSION);
    fs::remove_file(origin.served(VERSION, AMD64)).unwrap();
    let computer = Computer::new();
    let share = computer.local().join("share");
    fs::create_dir_all(&share).unwrap();

    origin.tries_to_install(VERSION, &computer).refusal();

    for (folder, names) in [(computer.local(), 1), (share, 0)] {
        assert_eq!(fs::read_dir(folder).unwrap().count(), names);
    }
}

#[test]
fn a_folder_that_cannot_be_written() {
    for below in [".local/bin", ".local/share/doc/hivemind"] {
        let origin = Origin::of(EARLIER);
        origin.releases(VERSION, &program_that_says(VERSION));
        let computer = Computer::new();
        origin.installs(EARLIER, &computer);
        let before = computer.files_in_local();
        let folder = computer.home().join(below);
        give(&folder, 0o500);

        let refusal = origin.tries_to_install(VERSION, &computer).refusal();

        give(&folder, 0o755);
        assert!(refusal.contains(folder.to_str().unwrap()), "{refusal}");
        assert_eq!(computer.files_in_local(), before);
    }
}

#[test]
fn a_folder_of_the_notices_that_cannot_be_made() {
    let origin = Origin::of(VERSION);
    let computer = Computer::new();
    let share = computer.local().join("share");
    for folder in [computer.folder_of_the_place(), share.clone()] {
        fs::create_dir_all(folder).unwrap();
    }
    write_a_program(&computer.place(), &program_that_says(EARLIER));
    let before = computer.files_in_local();
    give(&share, 0o500);

    let refusal = origin.tries_to_install(VERSION, &computer).refusal();

    give(&share, 0o755);
    let named = share.join("doc");
    assert!(refusal.contains(named.to_str().unwrap()), "{refusal}");
    assert_eq!(computer.files_in_local(), before);
}

#[test]
fn the_folder_of_the_try() {
    let origin = Origin::new();
    let told = origin.path("told");
    origin.releases(
        VERSION,
        &format!(
            "#!/bin/sh\necho \"$0\" >> '{}'\necho 'hivemind {VERSION}'",
            told.display()
        ),
    );
    let computer = Computer::new();

    origin.installs(VERSION, &computer);

    let told = fs::read_to_string(told).unwrap();
    let [started] = told.lines().collect::<Vec<_>>()[..] else {
        panic!("{told}")
    };
    assert!(
        Path::new(started).starts_with(computer.folder_of_the_place()),
        "{started}"
    );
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
    assert_eq!(computer.files_in_local().len(), 0);
}

#[test]
fn a_program_that_does_not_start_for_another_reason() {
    let computer = Computer::new();

    let refusal = refusal_of_a_program_that("echo 'Permission denied' >&2; exit 126", &computer);

    assert!(refusal.contains("Permission denied"), "{refusal}");
    assert!(!refusal.contains("C library"), "{refusal}");
    assert_eq!(computer.files_in_local().len(), 0);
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
