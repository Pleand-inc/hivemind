# Live as long as the session

## Why

`hivemind work take` starts a session, tells the server `session-started`, and ends. After that nothing on the computer knows whether the session lives. A session that ends without `hivemind work complete` or `hivemind work fail` stays on the web as started, and so does one that waits for ever at a question for a permission. The person who handed the work over cannot tell the two from a session that works.

## What Changes

- Each session that `hivemind` started gets a watcher: a process of `hivemind` that lives as long as the process of the session. `hivemind work take` starts it and ends as before, and the watcher stays when the terminal is closed.
- While the session lives, the watcher sends the server a heartbeat once a minute, `POST /works/<identifier>/heartbeats`.
- When the process of the session is gone, and the session told no end of its work, the watcher tells the step `session-ended`. Then it ends too.
- A step that the server did not take is sent again before the next heartbeat. Until now it waited for the next command of the session or the next run.
- `hivemind` knows the process of the session from the agent: the agent prints the id of the session that it started, and a second program lists the sessions with their processes. Without a setting they are `claude --bg` and `claude agents --json`. The new key `sessions` of the settings names another program for the list.
- A session counts as started when its process was found. When none is found within the 30 seconds of a start, the server hears `start-failed` with `outcome-unknown`.
- The next `hivemind work take` starts a watcher for each session that lost its own and told no end of its work, such as after a start of the computer. When the session is gone too, that watcher tells `session-ended`.
- A session is at work while it lives and told no end of its work. One that told an end can live on, and its watcher with it.
- `hivemind session list` shows a person the sessions that live, with their processes, whether each is at work, and whether it has a watcher. It leaves out a session whose process was replaced while it had none.

No program of `hivemind` stays up when no session lives, and nothing that the operating system keeps up is installed.

## What it costs

- A process of `hivemind` runs for each session. It looks at the process of the session every 10 seconds.
- A person who sets `agent` to another program than Claude Code has to set `sessions` too, and the agent has to print the id of its session. With an agent that does not, each start is told as `outcome-unknown`, and the work has to be handed over again.
- The life of the process is what counts. Claude Code can end the process of a session that finished its turn and that nobody opened for an hour. When such a session told no end, the web shows that it ended, although a person can open it again. The later steps of that session still reach the server, and its heartbeats do not come back.
- A heartbeat says that the process is there, and not that the session gets on. There are heartbeats while a session waits at a question for a permission, and after it finished its turn. One that finished its turn and told no end counts as at work until its process is gone.
- After the computer started again, nothing tells the server that the sessions are gone until somebody runs `hivemind work take`.
- What the watcher could not send is written nowhere. The web sees that the heartbeats stopped, and `hivemind session list` shows whether the watcher runs.

## What speaks against it

- The server could take a silence of some hours for an end. A session can work for hours without a step, and it can be dead after a minute.
- One program that stays up could watch every session. It would run also when there is no session, and something would have to keep it up.

## Not in this change

- who asks the server for work when nobody runs `hivemind work take`
- a watcher for a session that a person opened. The design says what such a unit finds ready
- what a server does with a work whose heartbeats stopped. Which computer gets a work is the server's to decide, and `hivemind` sends no work to another one
- telling the web that a session waits at a question, and bringing the answer to it
- the enrolling of a computer at a server, and a release
- a unit of systemd or of launchd
- the removal of the text of a work from the computer after its end

## Capabilities

### New Capabilities

- `watching-a-session`: the watcher, how it knows its session, what it sends and how it ends, and `hivemind session list`.

### Modified Capabilities

- `requests-to-the-server`: the heartbeat, the step `session-ended`, and what a server may do when heartbeats stop.
- `sessions-of-a-work`: the list of sessions, and when a session counts as started.
- `settings-of-a-computer`: the key `sessions`.
- `steps-of-a-session`: who tells a step that waits.
- `taking-work`: how a run ends whose watcher was not started.

## Impact

- `crates/hivemind-rules`: three functions with their proofs.
- `crates/hivemind`: the command line, the settings, the record, the requests, the start of the agent, the run, and new modules for the list of sessions, the process of a session, the watcher and `hivemind session list`. The crate `libproc` is added for macOS.
- `models/`: a third model, of the watching.
- `.github/workflows/checks.yml` and `proofs.yml`: the third model, and the proof that a wrong function in the place of each proven one breaks its rule.
- `README.md`: the command, the heartbeats and the key `sessions`.
