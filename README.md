# hivemind

A program on a person's computer that takes the work handed over on a web and starts an agent session for it. The computer asks a server outward and takes no connection from outside. A person registers the computer once, and the server is one whose address the person sets.

What is built is these commands. No server comes with them.

| Command | Who runs it | What it does |
| --- | --- | --- |
| `hivemind key set` | The person | Keeps the key by which the computer speaks to its server |
| `hivemind work take` | The person | Takes one work from the server and starts a session for it |
| `hivemind session list` | The person | Prints the sessions that live |
| `hivemind session watch <identifier>` | `hivemind` itself | Watches the session of a work until it ends |
| `hivemind work show <identifier>` | The session | Prints what the work asks |
| `hivemind work link <identifier> <address>` | The session | Tells the server that the session opened the pull request at this address |
| `hivemind work complete <identifier>` | The session | Tells the server that the session did what the work asks |
| `hivemind work fail <identifier>` | The session | Tells the server that the session did not do what the work asks |

The text that starts a session names the commands of the session to it. What the last three tell is a step of the work. A step that the server did not take waits on the computer. The watcher of the session tells it within about a minute. Without a watcher the next of these three commands for the same work tells it, or the next `hivemind work take` while the taking is on.

It is written in Rust. The taking of a work, the telling of its steps and the watching of its session each have a model in Quint. Four functions are proven with `cargo-anneal`: they decide whether time is left for a start, whether a process is that of the session, and what a watcher does next while that process is there and when it is not.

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

`folder` is where sessions are started, and `take` turns the taking on. Claude Code starts a session only in a folder whose trust prompt the person accepted once, and a repository of its own below such a folder has a prompt of its own. Nobody answers a question of a session that was started this way: one that asks for a permission waits, and the server hears that it lives and no further step of its work.

A session is started with `claude --bg`, and its process is found with `claude agents --json`. An agent other than Claude Code needs two more settings, each a list of texts with a program and its arguments. `agent` starts a session, prints the id of that session and ends. `sessions` prints the sessions as an array in JSON, each with its `id` and with the number of its process as `pid`. When the process is not found within 30 seconds after the start, the server hears that the start failed and that a session may run.

Keep the key that the server gave the computer, and take a work:

```sh
<a command that prints the key> | hivemind key set
hivemind work take
```

Whoever can hand over work on the web, and whoever controls the server, can then have an agent work on the computer, with the rights that the settings of the agent give.

A person who writes a server reads the spec `requests-to-the-server`.

## While a session lives

`hivemind work take` starts a watcher for the session and ends. The watcher is a process of `hivemind` that lives as long as the process of the session, also after the terminal was closed. No process of `hivemind` stays when no session lives, and nothing is installed that the operating system keeps up.

- Once a minute the watcher tells the server that the session lives. That says that its process is there, and not that the session gets on.
- When the process is gone, the watcher tells the server that the session ended, within 40 seconds, unless the session told an end of its work before. Then the watcher ends.
- A watcher that is missing, such as after a start of the computer, is started by the next `hivemind work take` while the taking is on. Until then the server hears nothing of that session.

`hivemind session list` prints a line for each session that lives, with a tab between its four parts:

| Part | What it says |
| --- | --- |
| 1 | The identifier of the work |
| 2 | The number of the process of the session |
| 3 | `working`, or `ended` when the session told an end of its work and its process is still there |
| 4 | `watched`, or `unwatched` when its watcher is missing |

## Checks

```sh
git submodule update --init
pnpm install
pnpm run test
pnpm run lint:rust
pnpm run format:check
pnpm run specs:check
pnpm run comments:check
for model in models/taking.qnt models/telling.qnt models/watching.qnt; do
  code-checks/node_modules/.bin/quint test "$model" --main asBuilt --backend typescript
  code-checks/node_modules/.bin/quint verify "$model" --main asBuilt --backend tlc --invariant safe
done
```

`quint verify` needs Java 21. The proof is checked on Linux with x86-64 alone, after `cargo anneal setup`:

```sh
cargo anneal verify --request crates/hivemind-rules/proof/request.json
```

A pull request runs all of it in the workflows `checks.yml` and `proofs.yml`, the proof when its crate or its workflow changed.

## Licence

Apache-2.0, in `LICENSE`.
