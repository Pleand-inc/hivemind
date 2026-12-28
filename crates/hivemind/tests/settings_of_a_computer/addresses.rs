#![cfg(test)]

use crate::computer::Computer;

fn computer_of(server: &str) -> Computer {
    Computer::with_settings(&format!(r#"{{"server":"{server}","folder":"/srv"}}"#))
}

#[test]
fn addresses_that_are_taken() {
    for server in [
        "https://work.example",
        "https://work.example:8443/hivemind",
        "http://localhost:4000",
        "http://127.0.0.1:4000",
        "http://[::1]:4000",
    ] {
        assert_eq!(computer_of(server).settings().server.text(), server);
    }
}

#[test]
fn addresses_that_are_not_taken() {
    for server in [
        "http://work.example",
        "http://localhost.work.example",
        "ftp://localhost",
        "work.example",
        "https:///hivemind",
        "https://ada@work.example",
        "https://work.example/?a=1",
        "https://work.example/#a",
        "https://:8443",
        "https://work.example:99999",
        "https://work.example:port",
    ] {
        let computer = computer_of(server);
        let refusal = computer.refusal_of_the_settings();
        assert!(
            refusal.contains(computer.settings_file().to_str().unwrap()),
            "{server}: {refusal}"
        );
        assert!(refusal.contains("\"server\""), "{server}: {refusal}");
    }
}
