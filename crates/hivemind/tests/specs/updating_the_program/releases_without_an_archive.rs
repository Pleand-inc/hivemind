#![cfg(test)]

use crate::updating_the_program::{FIRST, Updating};

#[cfg(target_os = "macos")]
#[test]
fn a_release_with_the_package_alone() {
    let updating = Updating::after_the_installation_of(&[FIRST]);
    updating.origin.releases(
        "0.10.0",
        &crate::updating_the_program::hivemind_that_says("0.10.0"),
    );
    let before = updating.computer.local_as_it_is();
    for version in ["0.4.0", "0.3.12"] {
        let refusal = updating.updates(&[version]).refusal();

        for part in [version, "0.4.0", "macOS"] {
            assert!(refusal.contains(part), "{version}: {refusal}");
        }
        assert_eq!(updating.origin.asked(), "", "{version}");
        assert_eq!(updating.computer.local_as_it_is(), before, "{version}");
    }

    updating.updates(&["0.10.0"]).done();

    assert_eq!(
        updating.computer.version_at_the_place(),
        "hivemind 0.10.0\n"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn such_a_release_on_linux() {
    let updating = Updating::after_the_installation_of(&[FIRST]);
    let script = updating.origin.served("0.4.0", "install.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    std::fs::write(
        script,
        r#"new="$HOME/.local/bin/new"
printf '#!/bin/sh\necho hivemind 0.4.0\n' > "$new"
chmod 755 "$new"
mv -f "$new" "$HOME/.local/bin/hivemind"
"#,
    )
    .unwrap();

    updating.updates(&["0.4.0"]).done();

    assert!(!updating.computer.place().is_symlink());
    assert_eq!(updating.computer.version_at_the_place(), "hivemind 0.4.0\n");
}
