# hivemind

A program on a person's computer that takes the work handed over on a web and starts an agent session for it. The computer asks a server outward and takes no connection from outside. A person registers the computer once, and the server is one whose address the person sets.

What is built is `hivemind work take`, which takes one work from the server and starts a session for it, `hivemind work show`, which prints what a work asks, and `hivemind key set`, which keeps the key by which the computer speaks to its server. No server comes with it. It is written in Rust. The taking of a work has a model in Quint, and the function that decides whether time is left for a start is proven with `cargo-anneal`.

The specs are in `specs/`, one folder a part, and a change to them is a unit in `units/`, kept with `spec-units`.

## Setting a computer up

Build the program with `cargo build --release --locked`, which writes `target/release/hivemind`. Then write `~/.hivemind/settings.json`:

```json
{
  "server": "https://work.example/hivemind",
  "folder": "/srv/projects",
  "take": true
}
```

`folder` is where sessions are started, and `take` turns the taking on. A session is started with `claude --bg`, unless `agent` names another program, as a list of texts. Keep the key that the server gave the computer, and take a work:

```sh
<a command that prints the key> | hivemind key set
hivemind work take
```

Whoever can hand over work on the web, and whoever controls the server, can then have an agent work on the computer, with the rights that the settings of the agent give.

A person who writes a server reads the spec `requests-to-the-server`.

## Checks

```sh
git submodule update --init
pnpm install
pnpm run test
pnpm run lint:rust
pnpm run format:check
pnpm run specs:check
pnpm run comments:check
code-checks/node_modules/.bin/quint test models/taking.qnt --main asBuilt
code-checks/node_modules/.bin/quint verify models/taking.qnt --main asBuilt --backend tlc --invariant safe
```

`quint verify` needs Java 21. The proof is checked on Linux with x86-64 alone, after `cargo anneal setup`:

```sh
cargo anneal verify --request crates/hivemind-rules/proof/request.json
```

A pull request runs all of it in the workflows `checks.yml` and `proofs.yml`, the proof when its crate or its workflow changed.

## Licence

Apache-2.0, in `LICENSE`.
