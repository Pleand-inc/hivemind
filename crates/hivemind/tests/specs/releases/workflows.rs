#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use crate::releases::{
    INSTALLING_THE_ARCHIVE, LOOK_AT_THE_VERSION, PLACE_OF_THE_INSTALLED_PROGRAM, PUBLISHING,
    STARTING_ON_LINUX, WRITING_THE_INSTALL_SCRIPT,
};
use crate::repository::{Event, Job, Workflow, root, text_of_the_file, workflow};

const BUILDING: [&str; 3] = ["macos", "linux-arm64", "linux-amd64"];
const WRITING_THE_NOTICES: &str = "Write the notices of the libraries";
const ACTIONS_THAT_CHANGE_NO_REPOSITORY: [&str; 4] = [
    "actions/checkout",
    "actions/setup-node",
    "actions/upload-artifact",
    "actions/download-artifact",
];

fn release() -> Workflow {
    workflow("release.yml")
}

fn checks() -> Workflow {
    workflow("checks.yml")
}

fn installers() -> Workflow {
    workflow("installers.yml")
}

fn one(key: &str, value: &str) -> BTreeMap<String, String> {
    BTreeMap::from([(key.to_owned(), value.to_owned())])
}

fn assert_that_nothing_is_passed_over(name: &str, job: &Job) {
    assert_eq!(job.condition, None, "{name}");
    assert_eq!(job.continue_on_error, None, "{name}");
    for step in &job.steps {
        assert_eq!(step.condition, None, "{name}: {step:?}");
        assert_eq!(step.continue_on_error, None, "{name}: {step:?}");
    }
}

fn files_of_the_release() -> Vec<PathBuf> {
    ["release", "release/macos"]
        .iter()
        .flat_map(|folder| fs::read_dir(root().join(folder)).unwrap())
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file())
        .collect()
}

#[test]
fn what_starts_the_workflow() {
    let to_main = BTreeMap::from([("branches".to_owned(), vec!["main".to_owned()])]);

    assert_eq!(
        release().on,
        BTreeMap::from([("push".to_owned(), Event::Filtered(to_main))])
    );
}

#[test]
fn what_makes_the_tag() {
    let release = release();
    let mut writing = Vec::new();
    for (name, job) in &release.jobs {
        for step in &job.steps {
            if let Some(action) = &step.uses {
                let action = action.split('@').next().unwrap();
                assert!(
                    ACTIONS_THAT_CHANGE_NO_REPOSITORY.contains(&action),
                    "{action}"
                );
            }
            let commands = step.commands();
            if ["gh ", "git push", "git tag", "curl"]
                .iter()
                .any(|word| commands.contains(word))
            {
                writing.push((name.as_str(), step));
            }
            assert_eq!(
                step.env.contains_key("GH_TOKEN"),
                commands.contains("gh "),
                "{step:?}"
            );
        }
    }

    let [(PUBLISHING, step)] = writing[..] else {
        panic!("{writing:?}")
    };
    assert_eq!(Some(step), release.jobs[PUBLISHING].steps.last());
    for part in [
        r#"gh release create "v$VERSION""#,
        r#"--target "$GITHUB_SHA""#,
        "--latest",
    ] {
        assert!(step.commands().contains(part), "{part}");
    }
}

#[test]
fn a_push_while_a_release_is_built() {
    let mut expected = one("group", "release");
    expected.append(&mut one("cancel-in-progress", "false"));

    assert_eq!(release().concurrency, expected);
}

#[test]
fn what_waits_for_each_job() {
    let release = release();
    let needs = |job: &str| release.jobs[job].needs.jobs();

    assert_eq!(needs("look"), [""; 0]);
    assert_eq!(needs("notices"), ["look"]);
    for job in BUILDING {
        assert_eq!(needs(job), ["look", "notices"], "{job}");
    }
    assert_eq!(
        needs(PUBLISHING),
        [&["look", "notices"][..], &BUILDING].concat()
    );
    assert_eq!(release.jobs.len(), 6);
    let looking = release.jobs["look"].step(LOOK_AT_THE_VERSION);
    assert!(looking.commands().contains("exit 1"));
    let writing = release.jobs["notices"].step(WRITING_THE_NOTICES);
    assert!(
        writing
            .commands()
            .starts_with("node release/notices-of-the-libraries.ts ")
    );
}

#[test]
fn what_holds_a_release_back() {
    let release = release();

    assert_eq!(release.permissions, one("contents", "read"));
    for (name, job) in &release.jobs {
        assert_that_nothing_is_passed_over(name, job);
        let permissions = if name == PUBLISHING {
            one("contents", "write")
        } else {
            BTreeMap::new()
        };
        assert_eq!(job.permissions, permissions, "{name}");
    }
}

#[test]
fn where_each_program_is_tried() {
    let release = release();

    for (name, starting, commands) in [
        ("linux-arm64", STARTING_ON_LINUX, r#"$("$PLACE" --version)"#),
        ("linux-amd64", STARTING_ON_LINUX, r#"$("$PLACE" --version)"#),
        (
            "macos",
            "Start the installed program as one of each processor",
            "for half in arm64 x86_64; do\n  said=$(arch \"-$half\" \"$PLACE\" --version)",
        ),
    ] {
        let job = &release.jobs[name];
        assert_eq!(job.env["ARCHIVE"], format!("hivemind-{name}.tar.gz"));
        let installing = job.step(INSTALLING_THE_ARCHIVE);
        assert_eq!(installing.id.as_deref(), Some("installed"));
        let trial = r#"release/try-archive.sh files/install.sh "files/$ARCHIVE""#;
        assert!(installing.commands().contains(trial), "{name}");
        let start = job.step(starting);
        assert_eq!(start.env["PLACE"], PLACE_OF_THE_INSTALLED_PROGRAM);
        assert!(start.commands().contains(commands), "{name}");
        let kept = job.steps.last().unwrap();
        assert_eq!(kept.with["path"], "files/${{ env.ARCHIVE }}", "{name}");
    }
}

#[test]
fn one_way_to_write_the_install_script() {
    let release = release();
    let of_the_publishing = release.jobs[PUBLISHING].step(WRITING_THE_INSTALL_SCRIPT);

    for job in BUILDING {
        let writing = release.jobs[job].step(WRITING_THE_INSTALL_SCRIPT);
        assert_eq!(writing, of_the_publishing, "{job}");
    }
}

#[test]
fn what_is_looked_at_in_the_signature_of_the_program_for_macos() {
    let release = release();
    let step =
        "Fail when a half of the installed program has another signature than one made ad hoc";

    let looking = release.jobs["macos"].step(step);

    assert_eq!(looking.env["PLACE"], PLACE_OF_THE_INSTALLED_PROGRAM);
    for part in [
        r#"codesign --verify --strict --all-architectures "$PLACE""#,
        "for half in arm64 x86_64",
        "'Signature=adhoc'",
        "'TeamIdentifier=not set'",
    ] {
        assert!(looking.commands().contains(part), "{part}");
    }
}

#[test]
fn the_build_of_each_program() {
    let release = release();
    let checks = checks();

    let reading = "Read the version and the releases of Rust and of Node";
    let read = release.jobs["look"].step(reading).commands();
    assert!(read.contains("rust=$(sed -n 's/^  RUST_RELEASE: //p' .github/workflows/checks.yml)"));
    assert!(checks.env.contains_key("RUST_RELEASE"));
    for (job, runner, build) in [
        (
            "macos",
            "macos-26",
            "cargo build --release --locked --target aarch64-apple-darwin --target x86_64-apple-darwin",
        ),
        (
            "linux-arm64",
            "ubuntu-24.04-arm",
            "cargo build --release --locked",
        ),
        (
            "linux-amd64",
            "ubuntu-24.04",
            "cargo build --release --locked",
        ),
    ] {
        let job = &release.jobs[job];
        assert_eq!(job.runs_on, runner);
        assert_eq!(job.env["RUST_RELEASE"], "${{ needs.look.outputs.rust }}");
        let rust = job.step("Put Rust on the runner").commands();
        assert!(rust.contains(r#"rustup default "$RUST_RELEASE""#));
        let builds: Vec<_> = job
            .commands()
            .into_iter()
            .filter(|commands| commands.contains("cargo"))
            .collect();
        assert_eq!(builds, [build]);
    }
}

#[test]
fn what_the_workflow_reads() {
    let texts = files_of_the_release()
        .into_iter()
        .map(|path| fs::read_to_string(path).unwrap())
        .chain([text_of_the_file(".github/workflows/release.yml")]);

    let mut signatures = 0;
    for text in texts {
        for word in ["secrets.", "secrets[", "notarytool", "Developer ID"] {
            assert!(!text.contains(word), "{word}");
        }
        for (_, identity) in text
            .match_indices("--sign")
            .map(|(at, _)| text.split_at(at))
        {
            assert!(identity.starts_with("--sign - "), "{identity}");
            signatures += 1;
        }
    }
    assert_eq!(signatures, 1);
}

#[test]
fn the_check_of_the_version_in_a_pull_request() {
    let checks = checks();
    let job = &checks.jobs["version"];
    let step = job.step(LOOK_AT_THE_VERSION);

    assert_eq!(job.condition.as_deref(), Some("github.base_ref == 'main'"));
    assert_eq!(job.continue_on_error, None);
    assert_eq!(step.condition, None);
    assert_eq!(step.continue_on_error, None);
    let of_the_release = &release().jobs["look"];
    assert_eq!(
        step.commands(),
        of_the_release.step(LOOK_AT_THE_VERSION).commands()
    );
}

#[test]
fn what_starts_the_check() {
    let without_a_filter = Event::WithoutAFilter(String::new());

    assert_eq!(
        checks().on,
        BTreeMap::from([("pull_request".to_owned(), without_a_filter)])
    );
}

#[test]
fn the_step_that_writes_the_notices() {
    let checks = checks();
    let job = &checks.jobs["linux"];
    let step = job.step(WRITING_THE_NOTICES);

    assert_eq!(job.condition, None);
    assert_eq!(job.continue_on_error, None);
    assert_eq!(step.continue_on_error, None);
    let condition = step.condition.as_deref().unwrap_or_default();
    assert!(!condition.contains("github."), "{condition}");
    let of_the_release = &release().jobs["notices"];
    assert_eq!(
        step.commands(),
        of_the_release.step(WRITING_THE_NOTICES).commands()
    );
}

#[test]
fn a_pull_request_that_changes_the_installers_makes_and_tries_the_files_of_a_release() {
    let release = release();
    let installers = installers();

    let Event::Filtered(filter) = &installers.on["pull_request"] else {
        panic!("{:?}", installers.on)
    };
    for path in ["release/**", ".github/workflows/release.yml", "Cargo.lock"] {
        assert!(filter["paths"].iter().any(|named| named == path), "{path}");
    }
    assert_eq!(installers.permissions, one("contents", "read"));
    assert_eq!(
        installers.jobs["look"].outputs,
        release.jobs["look"].outputs
    );
    for job in [&["notices"][..], &BUILDING].concat() {
        assert_eq!(installers.jobs[job], release.jobs[job], "{job}");
    }
    let (_, before_the_publishing) = release.jobs[PUBLISHING].steps.split_last().unwrap();
    assert_eq!(installers.jobs["files"].steps, before_the_publishing);
}
