# Take a work and start a session

## Why

A person hands work over on a web, and an agent on a computer of theirs is to do it. Today the work waits until somebody sits down at that computer and starts a session by hand.

- A program can start a session without a person: `claude --bg "<text>"` does it on macOS with Claude Code 2.1.358. What is missing is the program that asks a server for work and starts that command.
- A web that reached into the computer would open the computer to whoever controls the web. A computer that asks outward needs no open port and no login from outside.

## What Changes

- `hivemind`, one program in Rust for macOS and Linux, takes one work from a server and starts a session of an agent for it, with nobody at the keyboard.
- `hivemind work take` asks the server once, starts the session, tells the server how the start ended, and ends.
- `hivemind work show <identifier>` prints what a work asks, marked as handed over on the web. The session reads the work with it. The text that starts the session holds the identifier and no word that a person wrote on the web.
- `hivemind key set` keeps the key by which the computer speaks to the server. `hivemind` hands the key to no session.
- `~/.hivemind/settings.json` holds the address of the server, the folder in which sessions are started, whether the computer takes work, and the agent to start. A computer takes work only after its person turned the taking on.
- One identifier is started once on a computer, also when the program or the computer stops in the middle. A start whose end is not known is told as such and not tried again.
- The spec `requests-to-the-server` is the document from which a person writes a server.

## What it costs

- Whoever can hand over work as that person on the web, and whoever controls the server, can have an agent work on the computer. What that agent may do is set by the settings of the agent, and not by `hivemind`. That is why the taking is off until the person turns it on.
- The key lies in a file that only its person can read. A session runs as that person, so it can read the file if it goes and looks for it. `hivemind` hands the key to no session, and it cannot hide it from one.
- The session is told to go no further than opening a pull request. Nothing enforces that.
- What a work asks stays on the computer in `~/.hivemind/works/`, also after the work is done.
- When the computer cannot reach the server from the start of a session until the hold on the work ends, the server may give the work to another computer, and two sessions work on it.
- Each work uses the limits of the account with which the agent is signed in on that computer.

## What speaks against it

Tools that take work from a web and start an agent on a computer exist. They were read in their documents and sources and were not run.

- [Paseo](https://github.com/getpaseo/paseo) starts Claude Code and other agents on the computers of a person, and its [Hub](https://github.com/getpaseo/hub) starts them from an issue, a message, a schedule or a request over HTTP. Both are under Apache-2.0, and the computer connects outward.
- [Multica](https://github.com/multica-ai/multica) has a web board whose issues are claimed by a program on the computer, which starts the agent there and streams its results back. Its licence asks for a commercial agreement for a service that is hosted for others.
- The self-hosted runner of Claude Code takes sessions on a computer in the same way. It is for the plans Team and Enterprise.

What this program does that they do not:

- The queue stays with the web on which the work is handed over. With the Hub, the queue and the enrolled computers are the Hub's, and a request to it names one computer and one folder. Here the server of the person decides which computer gets a work.
- The computer tells the steps of a work to that server. The [public interface of the Hub](https://hub.paseo.sh/api/openapi.json) lists no operation that reads the steps of a run or that answers a question of one.
- The interface is two requests, which any server can answer.

What is given up for it: the asking, the starting and the enrolling are built again, although those tools already have them with screens, more agents and Windows.

## Not in this change

Each of these comes in a unit of its own:

- the later steps of a work, such as its pull request and its end, and the removal of its text from the computer
- the renewal of a hold, and what becomes of a work when its computer dies
- the enrolling of a computer at a server, which gives the computer its key
- an installer and a release, and a program that stays up and asks again and again, under launchd or systemd
- a question of a session to the person, and the answer from the web
- Windows without WSL
- a terminal that shows the session
- works of another kind than a session, such as a check

No server is part of this repository. The tests start one of their own.

## Capabilities

### New Capabilities

- `requests-to-the-server`: the two requests of a computer and the answers that it reads.
- `taking-work`: `hivemind work take`, what it does in which order, and what it does after it was stopped.
- `sessions-of-a-work`: how the agent is started, what it is told and not told, and `hivemind work show`.
- `settings-of-a-computer`: the settings, the key and `hivemind key set`.

### Modified Capabilities

- None.

## Impact

- `Cargo.toml`, `crates/hivemind` with the program, and `crates/hivemind-rules` with the function that is proven.
- `models/taking.qnt`, the model of the taking.
- `.github/workflows/`: the checks of a pull request, which the repository does not have yet.
- `README.md`: what the program does, how it is built and set up, and which spec a person who writes a server reads.
