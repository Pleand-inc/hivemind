#![cfg(test)]

use std::collections::BTreeMap;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::computer_that_sends::ComputerThatSends;
use crate::computer_with_checks::{Checkout, git};

const NAME_OF_THE_PERSON: &str = "Ada Lovelace";
const ADDRESS_OF_THE_PERSON: &str = "ada@engine.example";

fn files_within(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let bytes = fs::read(&path).unwrap();
                files.insert(path, bytes);
            }
        }
    }
    files
}

fn status_of(checkout: &Checkout) -> String {
    git(&checkout.0, &["status", "--porcelain=v2", "--branch"])
}

fn give_a_submodule(checkout: &Checkout, path: &str, source: &Checkout) {
    let source = source.0.to_str().unwrap();
    git(
        &checkout.0,
        &["submodule", "--quiet", "add", "--force", source, path],
    );
    checkout.commits_what_is_there();
}

fn change_files_of_each_kind(computer: &ComputerThatSends) {
    let checkout = computer.checkout();
    for file in ["staged", "staged-and-changed", "deleted", "tool"] {
        checkout.writes(file, "before\n");
    }
    checkout.commits(".gitignore", "ignored.txt\n");
    computer.push("main");
    checkout.writes("staged", "staged\n");
    checkout.writes("staged-and-changed", "staged\n");
    git(&checkout.0, &["add", "staged", "staged-and-changed"]);
    checkout.writes("staged-and-changed", "changed\n");
    fs::remove_file(checkout.0.join("deleted")).unwrap();
    checkout.writes("new", "new\n");
    checkout.writes("ignored.txt", "ignored\n");
    fs::set_permissions(checkout.0.join("tool"), Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn what_was_not_committed() {
    let computer = ComputerThatSends::new();
    change_files_of_each_kind(&computer);

    let output = computer.body_sent().output_on(
        &computer.another_computer(),
        "ls; cat staged staged-and-changed new; test -x tool && echo executable; test -x new || echo not",
    );

    assert_eq!(
        output,
        "file\nnew\nstaged\nstaged-and-changed\ntool\nstaged\nchanged\nnew\nexecutable\nnot\n"
    );
}

#[test]
fn a_change_right_after_a_commit() {
    let computer = ComputerThatSends::new();
    let checkout = computer.checkout();
    checkout.commits("file", "aaa\n");
    checkout.writes("file", "bbb\n");

    let body = computer.body_sent();

    let file = format!("{}:file", body.commit());
    let taken = computer.clone_that_took(&body);
    assert_eq!(git(&taken.0, &["show", &file]), "bbb");
}

#[test]
fn the_checkout_after_a_check() {
    let computer = ComputerThatSends::new();
    let checkout = computer.checkout();
    let source = Checkout::at(computer.home().join("sources/parts"));
    give_a_submodule(checkout, "parts", &source);
    change_files_of_each_kind(&computer);
    checkout.writes("parts/file", "changed\n");
    let parts = Checkout(checkout.0.join("parts"));
    let status = [status_of(checkout), status_of(&parts)];
    let files = files_within(&checkout.0);

    let body = computer.body_sent();

    assert_eq!(body.paths(), [".", "parts"]);
    assert!(files_within(&checkout.0) == files, "a file is another one");
    assert_eq!([status_of(checkout), status_of(&parts)], status);
    computer.assert_that_nothing_temporary_is_left();
}

#[test]
fn repositories_within_the_checkout() {
    let computer = ComputerThatSends::new();
    let checkout = computer.checkout();
    let source = |name: &str| Checkout::at(computer.home().join("sources").join(name));
    let (deep, parts, tool) = (source("deep"), source("parts"), source("tool"));
    give_a_submodule(&parts, "deep", &deep);
    give_a_submodule(checkout, "rules", &source("rules"));
    give_a_submodule(checkout, "parts", &parts);
    give_a_submodule(checkout, "empty", &source("empty"));
    checkout.commits(".gitignore", "cache\n");
    computer.push("main");
    git(
        &checkout.0,
        &["submodule", "--quiet", "update", "--init", "--recursive"],
    );
    git(
        &checkout.0,
        &["submodule", "--quiet", "deinit", "--force", "empty"],
    );
    let tool = Checkout::cloned_from(&tool, checkout.0.join("tool"));
    Checkout::cloned_from(&deep, checkout.0.join("cache"));
    checkout.writes("parts/file", "changed\n");

    let body = computer.body_sent();

    assert_eq!(body.paths(), [".", "parts", "parts/deep", "rules", "tool"]);
    let commit_of = |path: &str| {
        let part = body.parts.iter().find(|part| part.path == path).unwrap();
        part.commit.clone()
    };
    assert_eq!(commit_of("parts/deep"), deep.commit());
    assert_eq!(commit_of("tool"), tool.commit());
    assert_eq!(
        commit_of("rules"),
        Checkout(checkout.0.join("rules")).commit()
    );
    let output = body.output_on(
        &computer.another_computer(),
        "cat parts/file parts/deep/file rules/file tool/file; ls empty",
    );
    assert_eq!(output, "changed\none\none\none\n");
}

#[test]
fn who_made_the_commit() {
    let computer = ComputerThatSends::new();
    let before = computer.checkout().commit();
    let settings = format!(
        "[user]\n\tname = {NAME_OF_THE_PERSON}\n\temail = {ADDRESS_OF_THE_PERSON}\n[commit]\n\tgpgSign = true\n"
    );
    fs::write(computer.home().join(".gitconfig"), settings).unwrap();
    computer.checkout().writes("file", "changed\n");

    let body = computer.body_sent();

    let taken = computer.clone_that_took(&body);
    let commit = git(&taken.0, &["cat-file", "commit", body.commit()]);
    let beginnings: Vec<_> = commit
        .lines()
        .take_while(|line| !line.is_empty())
        .map(|line| line.split(" <").next().unwrap())
        .collect();
    assert_eq!(
        beginnings.get(1..),
        Some(
            &[
                &format!("parent {before}"),
                "author hivemind",
                "committer hivemind"
            ]
            .map(String::from)
            .each_ref()
            .map(String::as_str)[..]
        )
    );
    assert!(!commit.contains(NAME_OF_THE_PERSON));
    assert!(!commit.contains(ADDRESS_OF_THE_PERSON));
}
