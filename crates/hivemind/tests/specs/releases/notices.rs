#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde::Deserialize;
use tempfile::TempDir;

use crate::computer::text_of;
use crate::repository::{root, text_of_the_file};

const TARGETS: [(&str, &str); 4] = [
    ("aarch64-apple-darwin", "macOS"),
    ("x86_64-apple-darwin", "macOS"),
    ("aarch64-unknown-linux-gnu", "Linux"),
    ("x86_64-unknown-linux-gnu", "Linux"),
];
const KEPT_TEXTS: &str = "release/licences";
const NAMES_OF_A_TEXT: [&str; 6] = [
    "LICENSE",
    "LICENCE",
    "UNLICENSE",
    "COPYING",
    "COPYRIGHT",
    "NOTICE",
];

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    manifest_path: PathBuf,
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

struct Linked {
    licence: String,
    systems: Vec<&'static str>,
}

struct Notices {
    file: PathBuf,
    output: Output,
    _folder: TempDir,
}

fn notices_written_in(workspace: &Path) -> Notices {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("THIRD-PARTY-NOTICES.txt");
    fs::write(&file, "the notices of an earlier run").unwrap();
    let output = Command::new("node")
        .arg(root().join("release/notices-of-the-libraries.ts"))
        .arg(&file)
        .current_dir(workspace)
        .output()
        .unwrap();
    Notices {
        file,
        output,
        _folder: folder,
    }
}

impl Notices {
    fn sections(&self) -> BTreeMap<String, String> {
        assert!(self.output.status.success(), "{}", text_of(&self.output));
        let line = format!("\n{}\n", "#".repeat(80));
        fs::read_to_string(&self.file)
            .unwrap()
            .split(&line)
            .skip(1)
            .map(|section| section.split_once('\n').unwrap())
            .map(|(title, rest)| (title.to_owned(), rest.to_owned()))
            .collect()
    }
}

fn cargo(words: &[&str]) -> Vec<u8> {
    let output = Command::new("cargo")
        .args(words)
        .current_dir(root())
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", text_of(&output));
    output.stdout
}

fn libraries_that_cargo_names() -> BTreeMap<String, Linked> {
    let mut libraries = BTreeMap::new();
    for (target, system) in TARGETS {
        let edges = "normal,no-proc-macro";
        let tree = cargo(&[
            "tree", "--locked", "-p", "hivemind", "--target", target, "-e", edges, "--prefix",
            "none", "--format", "{p}\t{l}",
        ]);
        for line in String::from_utf8(tree).unwrap().lines() {
            let (library, licence) = line.split_once('\t').unwrap();
            if library.contains(" (/") {
                continue;
            }
            let linked = libraries
                .entry(library.replace(" v", " "))
                .or_insert_with(|| Linked {
                    licence: licence.trim_end_matches(" (*)").to_owned(),
                    systems: Vec::new(),
                });
            if !linked.systems.contains(&system) {
                linked.systems.push(system);
            }
        }
    }
    libraries
}

fn texts_in(folder: &Path) -> Vec<String> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            let name = path.file_name().unwrap().to_str().unwrap().to_uppercase();
            path.is_file() && NAMES_OF_A_TEXT.iter().any(|start| name.starts_with(start))
        })
        .map(|path| fs::read_to_string(path).unwrap())
        .collect()
}

fn assert_that_it_holds(section: &str, texts: &[String]) {
    assert_ne!(texts, [""; 0]);
    for text in texts {
        assert!(section.contains(text.trim_end()), "{text}");
    }
}

#[test]
fn the_libraries_of_each_system() {
    let mut sections = notices_written_in(&root()).sections();
    let metadata: Metadata =
        serde_json::from_slice(&cargo(&["metadata", "--locked", "--format-version", "1"])).unwrap();
    let libraries = libraries_that_cargo_names();

    let of_rust: Vec<_> = sections
        .keys()
        .filter(|title| title.starts_with("rust-standard-library "))
        .cloned()
        .collect();
    let [title] = &of_rust[..] else {
        panic!("{of_rust:?}")
    };
    let section = sections.remove(title).unwrap();
    assert!(section.contains("\nIn the program for: macOS, Linux\n"));
    let kept = root().join(KEPT_TEXTS).join(title.replace(' ', "-"));
    assert_that_it_holds(&section, &texts_in(&kept));

    assert_eq!(
        sections.keys().collect::<Vec<_>>(),
        libraries.keys().collect::<Vec<_>>()
    );
    for (title, linked) in &libraries {
        let section = &sections[title];
        assert!(
            section.starts_with(&format!(
                "Licence: {}\nIn the program for: {}\n",
                linked.licence,
                linked.systems.join(", ")
            )),
            "{title}"
        );
        let package = metadata
            .packages
            .iter()
            .find(|package| format!("{} {}", package.name, package.version) == *title)
            .unwrap();
        let carried = texts_in(package.manifest_path.parent().unwrap());
        if carried.is_empty() {
            let kept = root().join(KEPT_TEXTS).join(title.replace(' ', "-"));
            assert_that_it_holds(section, &texts_in(&kept));
        } else {
            assert_that_it_holds(section, &carried);
        }
    }
    for (library, systems) in [("libproc", "macOS"), ("linux-raw-sys", "Linux")] {
        let (_, section) = sections
            .iter()
            .find(|(title, _)| title.starts_with(library))
            .unwrap();
        assert!(section.contains(&format!("\nIn the program for: {systems}\n")));
    }
}

#[test]
fn a_library_that_a_test_or_the_build_alone_uses() {
    let sections = notices_written_in(&root()).sections();
    let lock = text_of_the_file("Cargo.lock");

    for library in ["rcgen", "serde_derive"] {
        assert!(lock.contains(&format!("name = \"{library}\"")), "{library}");
        let title = format!("{library} ");
        assert!(!sections.keys().any(|named| named.starts_with(&title)));
    }
}

#[test]
fn a_library_that_carries_no_text() {
    let sections = notices_written_in(&root()).sections();

    let (title, section) = sections
        .iter()
        .find(|(title, _)| title.starts_with("objc2-core-foundation "))
        .unwrap();
    assert!(section.starts_with("Licence: Zlib OR Apache-2.0 OR MIT\n"));
    let kept = root().join(KEPT_TEXTS).join(title.replace(' ', "-"));
    assert_that_it_holds(section, &texts_in(&kept));
}

fn workspace_whose_library_carries_no_text() -> TempDir {
    let workspace = TempDir::new().unwrap();
    let folder = workspace.path();
    for (package, version, rest) in [
        (
            "hivemind",
            "0.1.0",
            "[dependencies]\nbare = { path = \"bare\" }\n[workspace]\nexclude = [\"bare\"]\n",
        ),
        ("bare", "1.2.3", "license = \"MIT\"\n"),
    ] {
        let of_the_package = if package == "bare" {
            folder.join(package)
        } else {
            folder.to_owned()
        };
        fs::create_dir_all(of_the_package.join("src")).unwrap();
        fs::write(of_the_package.join("src/lib.rs"), "").unwrap();
        fs::write(
            of_the_package.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{package}\"\nversion = \"{version}\"\nedition = \"2024\"\n{rest}"
            ),
        )
        .unwrap();
    }
    let locked = Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(folder)
        .output()
        .unwrap();
    assert!(locked.status.success(), "{}", text_of(&locked));
    for entry in fs::read_dir(root().join(KEPT_TEXTS)).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if name.starts_with("rust-standard-library-") {
            keep_a_text_of(&name, folder);
        }
    }
    workspace
}

fn keep_a_text_of(library: &str, workspace: &Path) {
    let folder = workspace.join(KEPT_TEXTS).join(library);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("LICENSE"), "Do with it what you want").unwrap();
}

#[test]
fn a_text_of_another_version() {
    for kept in [Some("bare-1.2.2"), None] {
        let workspace = workspace_whose_library_carries_no_text();
        if let Some(library) = kept {
            keep_a_text_of(library, workspace.path());
        }

        let notices = notices_written_in(workspace.path());

        let said = text_of(&notices.output);
        assert_eq!(notices.output.status.code(), Some(1), "{kept:?}: {said}");
        assert!(said.contains("bare 1.2.3"), "{said}");
        assert!(!said.contains("rust-standard-library"), "{said}");
        assert!(!notices.file.exists(), "{kept:?}");
    }
}

#[test]
fn a_text_of_the_same_version() {
    let workspace = workspace_whose_library_carries_no_text();
    keep_a_text_of("bare-1.2.3", workspace.path());

    let sections = notices_written_in(workspace.path()).sections();

    let text = "\n--- LICENSE ---\n\nDo with it what you want";
    assert!(sections["bare 1.2.3"].contains(text));
}
