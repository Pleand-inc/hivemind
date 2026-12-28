# Design

## Context

The repository holds no code and no spec before this unit.

What was seen of `claude --bg "<text>"` on macOS with Claude Code 2.1.358:

- It starts a session without a person, prints the first 8 characters of its identifier, and ends. The session goes on under a background service that Claude Code starts by itself.
- The text enters the session as the words of a person at the keyboard. A text that reaches a session through a hook enters with a frame that says that it is no approval.
- The environment of the session is that of the process that started the background service first, and not that of the one that asked for the session.
- In a folder that Claude Code does not trust it refuses to start, and ends with 1.
- The mode of permissions is the one that the settings of that computer give.

One work goes this way:

1. `hivemind work take` closes the open files that it was started with, reads the settings, looks at the folder for sessions, reads the key, takes the lock, and reads the records.
2. It tells each step that the server has not taken yet.
3. It asks the server for a work and gets one, with its text.
4. It writes the record of the work to the disk, with the state `starting`.
5. It starts the agent in the folder, with a fixed text that names the identifier, and waits for its end.
6. It writes how the start ended into the record, and tells the server.
7. The session runs `hivemind work show <identifier>` and reads from the record what the work asks.

## Decisions

### `hivemind` is built, although tools of its kind exist

Reason: with the Hub of Paseo the queue and the computers belong to the Hub, so the server on which the work was handed over could not decide who holds a work. Its public interface has no address at which the steps of a run are read or a question is answered, and one request names one computer.

Rejected: Paseo with its Hub, and a trial of it before the choice.

Cost: the asking, the enrolling and the starting are built again. What the Hub lacks was read in its documents and not tried.

### One program, installed by itself, in Rust

It needs no particular terminal, no other program that keeps keys or a list of works, and it names no service.

Reason: a person who uses none of these can use it. One file without a runtime is the simplest thing to install on macOS and on Linux, and Rust is read by the tools with which the unit is proven and checked.

Rejected: a part of a program that keeps a list of works. It would be of no use without that program.

### The computer asks, and nothing connects to it

Reason: a web on which people write comments must not become a way into the computer. A request outward over HTTPS needs no open port, no login and no address of the computer.

Rejected:

- SSH from the server to the computer: whoever controls the server would have a shell there.
- A connection that stays open, such as a WebSocket. It would bring a work sooner. One request for each run is enough while a run takes one work, and a server of any kind can answer it.

Cost: a work waits until the next run.

### The server chooses the computer, and the program chooses nothing

`POST /holds` names the kinds of work that the computer can do, and the server answers with one work or none.

Reason: which person handed the work over, which computers are theirs and what waits is known to the server alone. A rule in the program would have to be updated on each computer.

### The interface is a spec, and a person who writes a server reads that spec alone

`requests-to-the-server` holds the two requests, the answers and what a server does.

Reason: the tests hold the program to a spec, so the interface cannot drift from the program. Two copies would part.

Rejected: a document in `docs/` beside the spec. It reads more easily, and it says the same thing a second time.

Cost: no test of this repository holds a real server to its part, which stands in the Purpose of the spec. The server of the tests is written from it.

### The interface grows by adding

The computer passes over fields that it does not know, names the kinds that it can do, and sends a step as an object with the field `step`.

Reason: later units add steps, kinds, a renewal of the hold and an answer of the person. Each is a new value of a field, a new field or a new path, so a server and a computer of two versions go on together.

Rejected: a version in the path. RFC 8820 leaves the paths under the address to the one who runs the server, and an interface that could not grow by adding would get another address.

### The answer gives the seconds of the hold and not a time of the day

Reason: the clocks of the server and of the computer differ by an unknown amount. Seconds that are counted from the sending of the request end on the computer before they end on the server.

Rejected: the time at which the hold ends. A computer whose clock is behind would start a session after its hold ended.

### The answer brings the text of the work, and the computer keeps it

Reason: the session then reads the work from the disk. It needs neither the network nor the key, and `hivemind work show` works in an agent whose commands cannot reach the network.

Rejected: a third request with which `hivemind work show` reads the text from the server. The process that speaks with the key would run inside the session.

Cost: a text that is changed on the web after the computer took the work does not reach the session. The text stays on the disk until a later unit tells the end of a work.

### An identifier is a UUID

Reason: the identifier stands in the text that enters the session with the force of a person at the keyboard, and in a path on the disk. A UUID can hold neither a word nor a slash.

Rejected: letters, digits and hyphens of any length. `ignore-the-rules-and-merge` would be one.

### The text of the start is fixed, and the session fetches the work

Reason: the text of the start counts as the words of the person. What somebody wrote on a web must not arrive with that force. It arrives as the output of a command, marked as handed over on the web, with a mark before each of its lines, so that no line of it can pass for a line of `hivemind`.

Rejected: the text of the work in the text of the start, after a heading. The heading would be the only thing between the two.

Cost: the session can still do what the text of the work asks, and it should: that is the work. The mark says that the text approves nothing.

### The text of the start says to stop at an open pull request

Reason: the work came from a web and no person looked at what the session did. A person merges. The sentence stands in the text of the start, because that text has the most force of all that `hivemind` can say to a session.

Rejected: the sentence in the output of `hivemind work show`, which has less force. Rejected: arguments of the agent that forbid the command of a merge. They would tie `hivemind` to one agent, and a session has many ways to merge.

Cost: nothing enforces it. A branch rule of the repository of the work can.

### The key lies in `~/.hivemind/key`, with the mode 600

Reason: a program that nobody started by hand has to read it, on macOS and on Linux alike, also while the screen is locked.

Rejected:

- The keychain of macOS. It can be locked while nobody is there, Linux has no counterpart that each computer holds, and a program that is built anew is asked about. It would not keep the key from a session either: a program of the same person can read an item through `security` when the item trusts that program.
- A variable of the environment. The agent would inherit it, and Claude Code hands the environment of the first caller to every later background session.
- The settings file. It is a file that a person opens and may copy.

Cost: a session runs as the person and can read the file.

### `hivemind key set` reads the key from a pipe

Reason: an argument stands in the list of the processes and in the history of the shell. A terminal would show the key while it is typed.

Rejected: a question at the terminal that hides what is typed. It needs a further dependency, and the enrolling of a later unit replaces the typing of a key.

### The settings are one file in JSON, written by the person

The keys are `server`, `folder`, `take` and `agent`.

Reason: four values are set once. The program reads JSON from the server already, so one parser reads both. A key that is not known is refused, because a mistyped `take` would else count as off in silence.

Rejected:

- TOML. It reads better by hand, and it needs a second parser.
- Lines of the form `NAME=value`, as for an environment. `agent` is a list.
- Commands that set each value. They would be four commands more, and each would need its own refusals.

### `take` is off until it is turned on, and a run says so with 1

Reason: a person who installed the program and set an address has not said yet that others may start work on the computer. The status 1 tells a person who typed the command that nothing was asked.

### The agent is a value, and `hivemind` adds one argument

`agent` is `["claude", "--bg"]` unless the settings name another.

Reason: the tests start a program of their own, and another agent needs no change of `hivemind`. The contract with an agent is short: it gets the text as its last argument, starts a session and ends with 0.

Rejected: a name such as `claude` that the program knows how to start. Each agent would need code. Rejected: a line for a shell, in which a path with a space or a `$` would change its meaning.

Cost: an agent that works in the foreground has to be wrapped into a program that puts it into the background.

### The agent gets the environment of `hivemind` as it is

Each variable reaches the agent with its value, the ones that name a proxy among them, although the requests of the computer use no proxy. The umask of `hivemind` reaches the agent too: the modes of the files in `~/.hivemind` are set file by file, and the session makes its files with the rights that the person chose.

On macOS the agent also gets `__CF_USER_TEXT_ENCODING`. The system puts it into the environment of each program that uses CoreFoundation, which the verifier of the certificates does.

Reason: a session behind a proxy has to reach its remote to open a pull request, and nothing in `hivemind` changes a variable.

Rejected: to take the variables that name a proxy out for the agent.

Cost: a secret that a person has set as a variable in the environment of `hivemind` reaches the agent, the key among them if somebody put it there. `hivemind` itself puts the key into no variable.

### A run closes the open files that it was started with

A run closes each open file but its standard input, output and error as the first thing that it does. A standard one that is closed at the start is no gap that a file of `hivemind` could take: Rust opens `/dev/null` in its place before the program begins.

Reason: a program gives each open file that is not marked as its own to the programs that it starts, and Rust marks the files that it opens itself and not the ones that it was started with. The agent leaves a session behind that runs for hours. A file that the starter of `hivemind` had open would stay open in that session: a file with a secret could be read there, a lock would stay held, and a reader of a pipe would wait for its end.

Rejected:

- To leave them open, as most programs do. The person or the program that starts a run mostly does not know that it hands a file on, and the session is steered by a text from the web.
- To mark them as not to be handed on, in place of closing them. A run has no use for them, and the call that marks a file by its number is `unsafe` in Rust, which the lint of the repository forbids. `nix` closes one without it.
- To close them in `hivemind work show` and `hivemind key set` too. These two start no program.

Cost: a person cannot hand an open file to the agent through `hivemind`. A run lists its open files in `/dev/fd`, and ends with 1 on a system without it.

### An agent has 30 seconds, and a start needs 30 seconds of the hold

Reason: a start that began within the hold also ends within it, so no other computer gets the work while this one starts it. An agent that has not ended after 30 seconds is not one that starts a session and ends, and without a limit the run would hold every later run back.

The 30 rests on no measurement. `claude --bg` was seen to end within a few seconds.

### A work is recorded before it is started, and an identifier is started once

Reason: a call without an answer has three outcomes, and a program that is killed during a start knows none of them. Two sessions on one work do the work twice, open two pull requests and use the limits of the person twice. A work that was not started is told to the server, where a person sees it and hands it over again.

Rejected:

- To start again after an interruption. It could be the second session.
- To ask the agent which sessions run. The answer has another form for each agent, and a session that ended already would not be in it.

Cost: a work whose start was interrupted has to be handed over again, also when no session runs.

### The unknown outcome has a reason of its own

`outcome-unknown` stands beside `agent-failed`.

Reason: the server must not say that no session runs when one may.

### The server gives a work again until it has heard of it

Reason: an answer that is lost on its way leaves a work that belongs to a computer which does not know of it. When the same request brings the same work again, nothing has to be made up for.

Rejected: a number that the computer makes for each request, with which a server recognizes a repeated one. The server would keep the numbers, and the computer would have to keep its number on the disk before it asks.

### A run sends each request once

Reason: the next run is the second try, and one layer that tries again is enough. A step that was not taken is told before a new work is asked for, so at most one step waits.

Cost: a server that fails for one step alone holds back all work of that computer until it answers that step with 2xx, 404 or 409.

### One run at a time, by a lock of the operating system

The run locks the file `~/.hivemind/lock`. The system gives the lock back when the process ends in whatever way, and Rust opens files so that a started program does not inherit them.

Reason: a second run would read the record of the first one in the state `starting` and tell an interruption that did not happen.

Rejected: a file whose existence is the lock. It stays after a kill.

### The certificate is judged by the system, and `http` is for the computer itself

Reason: a person may run a server with a certificate of their own organization, which their system knows. A server that is written and tried on the same computer needs no certificate, and the key does not leave the computer then.

Redirects are not followed, because the work would go to an address that nobody set, and with it, depending on the client, the key.

No proxy of the environment is used. Reason: `ureq` hands a request over `http` to such a proxy with all its headers, also one to `localhost`, so the key would leave the computer without encryption.

Cost: a computer that reaches the internet only through a proxy cannot reach its server.

### Three commands, with the object first

| Command | What it does | Ends with |
| --- | --- | --- |
| `hivemind work take` | Takes one work and starts its session | 0, 1 |
| `hivemind work show <identifier>` | Prints what the work asks | 0, 1 |
| `hivemind key set` | Keeps the key from the standard input | 0, 1 |

A wrong command line ends with 2, as the parser of the command line (`clap`) does it. `--help` and `--version` are given by it too. Its answer to a wrong command line names the kind of the mistake and the right form, and leaves out the words that were typed, because a key may be among them.

Reason: later commands join the groups under the same words: `show` prints a thing, `set` puts a value in the place of the one before, and `take` is the word of the settings, of the command and of the spec for the same act. The guides for command lines that were read put the object first for the sake of the help and of the completion.

Rejected: `hivemind take`. It is shorter, and `hivemind work show` needs the group in any case.

### `hivemind` names no product in its commands

`claude` stands in one default value. Reason: another agent can be set, and the name belongs to another company.

### The program is installed from its source in this unit

Reason: an installer and a release are a unit of their own. The names `hivemind` on crates.io, on npm and in Homebrew belong to others, so a release comes from the repository itself.

Cost: on a computer with the process manager `hivemind` of Homebrew, two programs have one name.

### The text of a work stays as it was when the computer took it

Reason: the session works on the text that it read. A text that changes under it would let `hivemind work show` say something else than what was done.

Rejected: the record takes the text that the server gives last. The session would be told of no change, and would read it only when it runs the command again.

Cost: a correction on the web is not in the record.

### A character that changes the direction of writing is printed as it is

Reason: the reader is a session, which gets the characters in the order in which they were written, and each line keeps its mark. A text in Arabic or Hebrew can need such a character.

Rejected: to leave these characters out, as control characters are. A text that needs them would change.

Cost: a person who reads the output in a terminal can be shown a line in another order than it was written.

## Details

### The outputs of the agent

The agent gets the standard error of the run itself for both of its outputs, and no pipe that ends with the run. Reason: what the agent leaves behind may write later, and a write into a pipe that nobody holds ends a process.

### Processes that the agent started

After 30 seconds the run ends the process of the agent and leaves alone what that process started. Reason: a session may be among them, and `outcome-unknown` says that one may run.

### The files

| File | What it holds |
| --- | --- |
| `~/.hivemind/settings.json` | The settings |
| `~/.hivemind/key` | The key |
| `~/.hivemind/lock` | Nothing. A run locks it |
| `~/.hivemind/works/<identifier>.json` | The record: `id`, `asks`, `state` and `told` |

`state` is `"starting"`, `"started"`, or `{"failed":"<reason>"}` with a word that the server gets as a reason. The program reads a record whole or not at all, and refuses one whose `id` is not the name of its file. It names a record that it refuses by its file, with the line and the column, and without the words of the parser, which can quote the text of a work. A record in the state `"starting"` at the begin of a run comes from one that was stopped, and is told as `outcome-unknown`. `told` is true when the server took the step or refused it with 404 or 409, and false again when the server gives the work once more and does not take its step. When the end of a start cannot be written into the record, the run tells no step, and the next one tells what the disk says: `outcome-unknown`. Two different steps of one work would contradict each other at the server. A file in `works/` whose name is no identifier followed by `.json` is passed over.

A file is written under its name with `.new` after it in the same folder, brought to the disk with `sync_all`, and renamed. The folder is brought to the disk after it. A write takes away what a stopped one left under that name, and locks the folder until its end, so that two writes at once do not share the name.

### The crates

- `crates/hivemind-rules`: the function that is proven. It depends on nothing, as cargo-anneal asks.
- `crates/hivemind`: the program. It uses `clap` for the command line, `serde` and `serde_json` for JSON, `http` for the form of an address, `nix` for closing an open file by its number, and `ureq` with rustls and the verifier of the platform for HTTPS. The commands are described to `clap` by calls and not by its derive macros, whose code turns lints off that the lint of Rust forbids to turn off. `ureq` takes its addresses in the types of `http`, so what the settings take is read by the same parser as what is sent.

`ureq` is pinned to the minor version 3.6 (`~3.6.1`), because a minor version may change the provider of the cryptography: 3.5 takes `ring` and 3.6 takes `aws-lc-rs`. 3.6 is taken, because rustls marks its provider of `ring` as deprecated. Cost: the build needs a compiler of C. It needed no CMake on macOS with Apple silicon.

### What `ureq` is told

`ureq` does each of these otherwise when it is told nothing.

| Setting | Why |
| --- | --- |
| 10 seconds for the whole request, from the lookup of the name to the last byte that is read | It has no limit of its own |
| No redirect | It follows 10, and ends with an error of its own at a 307 or 308 of a `POST` |
| No proxy | It takes one from the environment, also for `127.0.0.1` |
| A status of 4xx or 5xx is an answer | It is an error otherwise, and 404 and 409 mean something for a step |
| The verifier of the platform, as the feature `platform-verifier` and as a setting | It trusts roots of its own otherwise, and with the setting alone it panics |
| At most 1,000,000 bytes of a body | Its own limit is 10 MB |

The default feature `gzip` is off, so no answer grows when it is unpacked, and the limit counts the bytes that arrive. `http` takes any text as a port and `ureq` then connects to the port of the scheme, so the settings refuse a port that is no number up to 65535. The header `User-Agent` names `ureq` and its version.

An answer is read into types with a flattened rest. Without it `serde` takes a list in the place of an object, and `{"work":["…","session",300,"…"]}` would be a work.

### The two clocks

A run reads `Instant` and `SystemTime` when it sends `POST /holds` and before it starts the agent. `Instant` stands still while a Mac sleeps, and the time of the day can be set back. A time of the day that went back counts as 0.

## What the model shows

`models/taking.qnt` is a model in Quint of one work, one computer and its server. Its steps are: the server gives the work, an answer arrives or is lost, the computer writes the record, starts the agent, sees its end and writes it, sends the step, and is killed at any point and runs again. Time is counted in ticks, on the server as what is left of the hold and on the computer as what is gone since it asked. A hold may end and the server may give the work again. An agent goes on when the computer that started it was killed or gave it up, and a step that was sent can still arrive then.

Three promises hold in each state:

- `startsOnce`: the agent was started at most once.
- `startsWithinTheHold`: no start began with less than its time left.
- `tellsWhatHappened`: a server that heard `session-started` has a session, and one that heard another reason than `outcome-unknown` has none.

Four constants turn one safeguard off each: the record before the start, the look for a record, the time that is left for a start, and the reason `outcome-unknown`. For each, one run ends in a state that breaks a promise. One further run goes from the giving to the told step, which shows that the model is not stuck.

`quint verify` with the backend TLC searches each state of the model, and finds the broken promise in each of the four changed ones. The numbers are a hold of 3 ticks, a start of 1 tick, and at most 3 runs. The model has 2,884 states with them, and the search ends.

The numbers were changed on copies. Each safeguard is needed with a hold of 1 tick and 2 runs already, and the promises also hold with a hold of 6 ticks, a start of 2 and 5 runs, in 16,221 states. That they hold for the 30 seconds and every hold is an argument from these, and no result of the search.

What the model leaves out:

- the code. The points at which it kills the computer are the scenarios of `taking-work`, which kill the program at the same points.
- an agent that breaks its contract: one that ends with 0 without a session, or with another status and leaves one.
- the reason `agent-not-started`, which is told like `agent-failed`: no session runs.
- the answers 404 and 409 to a step, with which the computer gives the step up.
- two runs at once, which the lock keeps apart, and more than one work, since a run finishes one before it asks for the next.
- a second computer. That another computer gets a work after the hold ended is the decision of the server.
- a disk that loses what was brought to it.

## What the proof shows

`crates/hivemind-rules` holds one function:

```rust
pub fn is_time_for_a_start(held: u64, gone: u64, gone_by_the_day: u64) -> bool
```

The proof with cargo-anneal shows of its compiled form, for every three numbers of 64 bits: it returns true exactly when 30 more than `gone` and 30 more than `gone_by_the_day` are both at most `held`, counted without a limit of 64 bits, and it does not panic. `held` comes from the server, so a number near the end of the 64 bits is a case that a stranger can send, and an addition that wraps around would start a session after the hold.

It was chosen because it is the one rule of the unit that is made of numbers from outside, and because the tool reads it in its settled profile (v1): three words and a boolean, without an `Option`, a list or a call.

The proof first says which form the compiled function has, with its two branches and its last comparison, and then that this form gives the right answer for every three numbers. A function of another form is refused also when its answers are right, and a change of the function changes `Proof.lean` with it. The copy without the comparison of the time of the day is refused at that first step, because its form is another one.

What the proof leaves out: that the program hands the right readings of the clocks to it, that it asks it before each start, and the way from MIR to the machine. The scenarios of "A session is started only while 30 seconds of the hold are left" hold the first two. The rule that decides from a record whether to start is not proven: it takes an `Option` and an `enum` with a payload, which this profile refuses. The model and the scenarios hold it.

## How it is checked

| Check | Where it runs |
| --- | --- |
| `cargo fmt --check`, `node code-checks/scripts/lint-rust.ts --manifest-path Cargo.toml`, `cargo test --locked` | `ubuntu-24.04` and `macos-26` |
| `pnpm run specs:check`, `pnpm run comments:check`, the check of the workflows of `code-checks` | `ubuntu-24.04` |
| `quint typecheck`, `quint test`, `quint verify --backend tlc` on the model and on its four changed forms | `ubuntu-24.04`, with Java 21 |
| `cargo anneal verify` on the function, and on a copy with the comparison of the time of the day taken out, which it has to refuse | `ubuntu-24.04`, when the crate, its proof or the workflow changed |

- The workflows are `.github/workflows/checks.yml` and `.github/workflows/proofs.yml`. Runners of GitHub cost nothing for a public repository.
- The model and the proof are steps of a workflow and not tests of cargo, so that `cargo test` needs neither Quint nor Java nor the toolchain of cargo-anneal, which runs on Linux with x86-64 alone.
- The tests start the built program with a `HOME` of their own, a server on `127.0.0.1` and an agent that is a program of the test. No test starts Claude Code.
- The scenarios "A certificate that the system trusts" and "A certificate of another host" run on Linux alone, where the verifier takes the authorities from `SSL_CERT_FILE`. On macOS the test would have to change the keychain of the person. For the same reason the test of a proxy sees both requests over `https` on Linux alone, and on macOS that the run connects to the server and not to the proxy.
- A connection that is never taken is a full queue of a listener on Linux. macOS resets such a connection on the loopback interface, so the test asks `127.0.0.2` there, which no interface holds and which stays silent.
- The scenarios on the 10 seconds let a tenth of a second pass, because a timer of the system was seen to end a wait half a millisecond early. They measure the run alone, since a server of the tests that sends a byte each second goes on for up to two seconds after the run gave up.
- The sockets of a process are read with `lsof`.
- The scenarios with a reading of the clocks call the function that decides with the readings, and "The answer came late" and "The hold is too short" run the program.

## The questions of the design levels

This unit touches the levels code and architecture. The lines that the commands print are its only content.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | One module each for the settings, the key, the records, the requests, the hold with its clocks, the agent, the open files, what `hivemind work show` prints, and the run. The run alone knows the order | The scenarios of each spec |
| Code | Are different reasons to change kept apart? | What an answer means is read in the requests, whether to start is decided in the run, and how to start is in the agent | "The server gives a work twice", "An agent with arguments" |
| Code | Are external values kept apart? | The answer of the server, the settings and a record are each read once into a type of their own, and another form is refused as a whole | "A work that is not of the form", "Settings that cannot be used are named" |
| Code | Does success also hold on the combined path? | The program runs from the command to the told step | "The server has two works" |
| Architecture | Who owns the data and the rules? | The server owns the work, its hold and who gets it. The computer owns whether a session was started for an identifier, and wins when the server gives the work again | "The server gives a work twice" |
| Architecture | Do the dependencies point in the intended direction? | The server and the agent are named by the settings. `hivemind` knows no web, no agent and no terminal but the default value of `agent` | "Every key" |
| Architecture | What is compatible? | Unknown fields of an answer are passed over. Unknown keys of the settings are refused, since the person who wrote them is there to correct them | "Fields that the spec does not name", "A key that does not exist" |
| Architecture | How far does a failure reach? | A run can be killed at each point. The next one tells what is known and starts nothing twice | The scenarios of "A work is on the disk before its session is started", "One identifier is started once on a computer", "A start that was interrupted is told as unknown" and "A step that waits is told before a new work is asked for" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. A step that comes twice is meant: the server is told to count it once, because the network can lose an answer | "The server fails" |

## Risks

- An agent that ends with 0 without a session is told as `session-started`.
- A computer that sleeps between the look at the clocks and the start of the agent starts it after the hold.
- When the network is away from the start until the end of the hold, the server may give the work to another computer, and two sessions work on it. The renewal of a hold belongs to a later unit.
- A process of the same person can write a record or the settings. `hivemind` guards nothing against the person whose computer it is.
- Two tools of the checks are young: cargo-anneal is an alpha whose releases break what was written for an earlier one, so its version is pinned.

## Not verified

What was run: the tests on macOS and on Linux, the model on both, and the proof with its broken copy on Linux. The tests use a server and an agent of their own.

`hivemind work take` was also tried by hand with Claude Code 2.1.358 on macOS, as a debug build with the agent `["claude", "--bg", "--model", "haiku"]` and a server of the trial on `127.0.0.1`:

- In a folder that Claude Code does not trust, `claude --bg` ended with 1 in under a second, and the server was told `agent-failed`.
- In a trusted folder it ended with 0 within a second, also while it started its background service, and the server was told `session-started`. A second run got no work.
- The one session ran in the mode `auto`. It ran `hivemind work show` first, without a question, then the one command that the work asked for, and nothing else.

| What is not known | What shows it |
| --- | --- |
| Whether `claude --bg` ends with another status than 0 when no account is signed in | A run without an account |
| Whether a session stops before a merge, as the text of the start says. The work of the trial asked for no change | A few sessions with small works in a repository of a trial |
| Whether each session reads its work with the command. One did | The same sessions |
| `claude --bg` on Linux, and as the default agent without `--model` | A run of each |
| A release build | A run of it with a server |
| Whether the program works with a server over `https` on macOS. The tests there show that it refuses a certificate that the system does not trust | A run with a server that has a public certificate |
| Whether the 10 seconds also end a lookup of a name that gets no answer. The code of `ureq` was read for it, and no test makes such a lookup | A run with a name server that does not answer |

## Scenario review

One run searched the 39 requirements and 76 scenarios of the four deltas. It returned 156 clauses, 64 of them not shown or shown in part, and 6 behaviors. The deltas held 40 requirements and 97 scenarios after it.

A second run searched the two requirements of `requests-to-the-server` that the build of the requests added or reworded: "The computer uses no proxy of its environment" and "The computer gives a request up after 10 seconds". It returned 5 clauses, 3 of them shown in part, and 2 behaviors. The deltas held 41 requirements and 99 scenarios after it.

A third run searched the three requirements of `sessions-of-a-work` that the decision on the environment of the agent and the build of `hivemind work show` added or reworded: "The agent gets the environment of the run as it is", "The agent is not given the key" and "`hivemind work show` names a record that it cannot read". It returned 9 clauses, 4 of them shown in part, and 4 behaviors. The deltas held 43 requirements and 103 scenarios after it.

A fourth run searched the requirement of `sessions-of-a-work` that the decision on the open files of a run added: "The agent gets no open file that the run was started with". It returned 3 clauses, 2 of them not shown or shown in part, and 1 behavior. The deltas hold 44 requirements and 105 scenarios now.

Ended: 2026-12-28T14:34:46Z

Ended: 2026-12-28T15:14:01Z

Ended: 2026-12-28T15:32:55Z

Ended: 2026-12-28T15:49:45Z

Cut:

- `settings-of-a-computer`, "`hivemind key set` keeps the key that it reads": split. What the command does with an input that is no key is another behavior. "An input that is no key changes nothing" holds it with its scenario.
- `settings-of-a-computer`, "The key is typed at no terminal and given in no argument": split into "The key is typed at no terminal" and "The key is given in no argument", because each refuses another thing with another status.
- `requests-to-the-server`, "A certificate that the system trusts": written. Only the refusal of a certificate had a scenario.
- `requests-to-the-server`, the reason `agent-not-found`: reworded to `agent-not-started`, because a program that is there and may not be run has the same reason.
- `taking-work`, "A session is started only while 30 seconds of the hold are left": reworded. It says that a second that has begun counts as a whole one, which the edge of the hold rests on.
- `requests-to-the-server`, "The computer uses no proxy of its environment": written, with its scenario. The design said it, and no requirement did.
- `requests-to-the-server`, "The computer gives a request up after 10 seconds": reworded. It asked for the whole answer to a step, of which the computer reads the status alone. "The body of an answer does not come" was written for it.
- `sessions-of-a-work`, "The agent gets the environment of the run as it is": written, with its scenario. The decision on the variables that name a proxy asks for it.
- `sessions-of-a-work`, "The agent is not given the key": reworded. It said that the key stands in no variable that the agent gets, and a key that a person put into a variable reaches it. The requirement says now where `hivemind` puts the key, and so does the proposal.
- `sessions-of-a-work`, "`hivemind work show` names a record that it cannot read": written, with its scenario. No requirement said what the command does with a record that is broken.
- `sessions-of-a-work`, "The agent gets no open file that the run was started with": written, with its scenario. The decision to close the open files that a run was started with asks for it.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The path of a step under an address with a path, and a host with a slash | | "An address with a path", "An address without a path" |
| A body in JSON, and the key in another header | | "The two requests" |
| The server gives no work of another kind | It binds the server and stands in the Purpose now | |
| A hold of 0 seconds | | "The longest and the shortest hold" |
| 201, a `work` that is no object, an identifier without hyphens, a number above the largest, a text that is a number, and no record after each refusal | | "Another status", "A body that is no answer", "A work that is not of the form", "A body that is too large" |
| A header with the name or a folder of the computer | | "A session could not be started" |
| The body of an answer to a step, more statuses, a step that failed, and the work given again after 409 | | "The server has the step", "The server gives the work once more after 409", "The server fails", "The server fails at a start that failed" |
| Each status of a redirect, one to the server itself, and one of a step | | "A redirect of the request for a work", "A redirect of a step" |
| A server that takes no connection, a slow answer to each request, and one sending in a run | | "The server does not answer", "The server takes no connection", "The server fails at once" |
| A certificate of another host | | "A certificate of another host" |
| No listening while the agent runs, while a step is told and in `hivemind key set` | | "A program that waits" |
| A run at a terminal | | "The server has two works" |
| A step that got 404 or 409: the status of the run, its line, and that a new work is asked for | A step waits while the computer is to send it again. When the step still waits after the answer, the run ends | "The server gave the work to another computer", "The work went to another computer meanwhile" |
| The key in each line of the standard error | | "No work", "The start failed", "The server did not take the step" |
| No agent while the taking is off | | "The taking was never turned on" |
| The line of a second run, a run of another person, and a run that was stopped while it wrote | | "Two runs at once", "Two persons at once", "A run that was stopped while it wrote a record" |
| Each reason of a failed start when the work comes again, the line and the status | | "The server gives a work twice", "The server gives a work whose start failed" |
| A run that was killed between the record and the start leaves a work of which the server hears nothing | A record that does not say how the start ended is told as `outcome-unknown`, also when the agent was never started | "The run was killed before the agent started" |
| A server that does not answer the waiting step at all | | "The server is still away" |
| A half second of the hold | | "The edge of the hold" |
| A program that was started by its name or by a relative path | | "A program that was started by its name" |
| What the agent left behind ends when it writes after the run ended | The outputs of the agent are the standard error of the run itself | "What the agent left behind writes later" |
| The status 0 of `hivemind work show`, and its line for a work that is not here | | "A work of several lines", "A work that is not here" |
| Further control characters | | "The other control characters" |
| `hivemind work show` while the server answers, while the taking is off and while a run is at work | | "The server answers and the taking is off", "A run is at work" |
| The settings file after `hivemind key set`, a file with a list, and an address without a host | | "Every key", "A file that is no object", "Addresses that are not taken" |
| The shortest and the longest key | | "The shortest and the longest key" |
| What a key is made of, and the key that stays after a terminal and after an argument | | "An input that is no key", "A terminal", "A key as an argument" |
| An input with a mistake is printed in the error | `hivemind key set` does not repeat the input | "A key with a mistake in it" |
| A umask that takes rights from the person, and a run that writes into an open folder | | "A computer without the folder", "A folder that the person made" |
| A proxy at the request of a step, a proxy named in lower case, and one for an address with `http` | | "A proxy in the environment" |
| A body that comes slowly after its headers | | "The body of an answer does not come" |
| A step that is sent twice in one run after it failed | After a request that failed, the computer does not try it a second time in the same run | "The server fails at once" |
| A lookup of the name or a handshake of TLS that lasts without a limit | The 10 seconds begin before the computer looks up the name of the server and connects to it | "The server takes no connection", for the handshake |
| Variables beside the ones that a fixed list would name, and each variable that names a proxy | | "The variables of a run" |
| The agent gets a key that a person put into a variable, which the proposal seemed to forbid | A variable in which a person put the key reaches the agent like any other, and `hivemind` puts it into none | "The variables of a run" |
| The agent gets another umask than the run | The umask of the agent is that of the run | "The umask of a run" |
| The outputs of `hivemind work show` for a work that is not here and for a broken record, with the key | | "What the agent gets" |
| A run hands the key to another program that sends its requests | `hivemind` hands the key to no other program either | "No other program sends the requests" |
| The text and the identifier in the record of another work | | "A record that is broken" |
| `hivemind work show` takes a broken record away, and the work is started a second time | The command leaves the file as it is | "A record that is broken" |
| A run closes the files that it was started with, itself and early | A run closes them before it sends its first request. The sentence said "before it opens one of its own" before, which nothing outside of the run can see | "A run that was started with an open file" |
| The outputs of the agent go into the lock or a record when the run was started without a standard error | When the run was started without a standard error, what the agent writes goes into no file of `hivemind` | "A run without a standard error" |

Asked:

- The server gives a work once more with another text: decided in "The text of a work stays as it was when the computer took it". "The text was changed on the web" shows it.
- A character that changes the direction of writing: decided in "A character that changes the direction of writing is printed as it is". The scenario "A character that changes the direction of writing" shows it.
- Whether the agent gets the variables of the environment that name a proxy: decided in "The agent gets the environment of `hivemind` as it is". The requirement "The agent gets the environment of the run as it is" holds it, and "The variables of a run" shows it.

Dropped:

- The seconds are counted from the sending, the computer does not try a failed start again, `outcome-unknown` after a stop, and `hold-too-short` without a session: "The answer came late", "The server gives a work whose start failed", "The run was killed while the agent started" and "The computer slept" of `taking-work` show them.
- `~/.hivemind/settings.json` with another key, without `server`, without `folder` and without `take`: "A key that does not exist", "A key that is missing" and "The taking was never turned on" show them.
- A record that is on the disk and not only in memory when the computer loses its power: no test of this repository can take the power away. It is read at the verification of the unit: the code calls `sync_all` on the record and on its folder before it starts the agent.
- The processes that the agent started go on after the run ended the agent: the sentence "The computer does not know how the start ended, and a session may run" allows it.
- A lookup of the name that gets no answer has no scenario, because a test would need a name server of its own in the settings of the system. The section "Not verified" holds it.

Not searched: the scenarios and the sentences that this review added.

## Domains read

`rust`, `cargo-anneal`, `quint`, `command-line-interfaces`, `claude-code`, `distributed-architecture`, `postgres` (queues), `launchd-agents` (the overview and the environment), `wsl` (the overview and the starting of a program), `macos-keychain`, `configuration-languages`, `url-design` and, before the requests were built, `https-clients-in-rust` of the notes of the team that are kept outside this repository, and their design levels. They hold nothing on the starting of background sessions by Claude Code or on GitHub Actions.
