#![cfg(test)]

use super::assert_refused_for;
use crate::computer::Computer;

fn settings_with(server: &str) -> String {
    format!(r#"{{"server":"{server}","folder":"/","take":true}}"#)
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
        let computer = Computer::with_settings(&settings_with(server));
        assert_eq!(computer.settings().server.text(), server);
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
        assert_refused_for("server", |_| settings_with(server));
    }
}

#[test]
fn a_server_that_answers_gets_no_request_at_an_address_that_is_not_taken() {
    assert_refused_for("server", |address| {
        settings_with(&address.replace("//", "//ada@"))
    });
    for end in ["/?a=1", "/#a"] {
        assert_refused_for("server", |address| {
            settings_with(&format!("{address}{end}"))
        });
    }
}
