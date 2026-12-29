# Take work while a session is open

## Why

A computer takes work only when somebody runs `hivemind work take`. So a work that was handed over on the web waits until a person thinks of the command, also while that person sits at the computer with Claude Code open. The steps and the end of a session that was cut off by a restart of the computer wait for the same command.

## What Changes

- While a person has a session of Claude Code open on a computer, that computer asks the server for work, and starts a session for each work that it gets. The person gives no command for it.
- `hivemind hook add` puts one hook into the settings that Claude Code has for a person, and `hivemind hook remove` takes it out again. Every other setting and every hook of somebody else stays.
- Claude Code runs the hook when a session begins. For a session that a person opened, the hook starts a companion: a process of `hivemind` that lives as long as the process of that session. A run of `claude -p`, a session in the background and a cloud session get none, so a session that was started for a work asks for no work.
- While `take` is `true`, the companions of a computer ask one at a time. What one of them does is a round: what one `hivemind work take` does, with the records, the watchers and the steps of today. When the session of one companion ends, the others go on.
- A round follows 30 seconds after the last one. After rounds that failed the pause grows to 5 minutes, and the server can name another pause with the header `Retry-After`.
- The new key `concurrent` of the settings says how many sessions of works may be at work before the companions ask for no more. Without it the number is 1.
- `hivemind hook show` tells a person whether the hook is there, how many sessions have a companion, and when the last round was and what it met.

A computer without an open session asks for nothing. Nothing is installed that the operating system keeps up.

## What it costs

- The hook stands in a file that belongs to Claude Code. `hivemind hook add` writes that file anew, with an indent of two spaces.
- Each open session has a process of `hivemind`, which looks every 10 seconds whether the session is there.
- A session that was open before `hivemind hook add` has no companion until Claude Code begins a session in it again, such as after `/clear`.
- A work can start on a computer whose person is in the middle of something else. `take` or the hook turns that off.
- With `concurrent` at 1, a session that waits at a question for a permission holds back each further work until somebody answers it or ends it.
- `hivemind work take` ends with "another run is at work" when a person runs it during a round.
- What tells a session that a person opened from the others is a variable and an option of Claude Code that its documentation does not name. When the variable is gone, the hook fails where the person sees it, and the computer takes no work.

## What speaks against it

- A person can run `hivemind work take` in a loop of the shell. The loop goes on without a session, starts any number of sessions, and has to be started again after each restart.
- A program that the operating system keeps up would also take work while no session is open. Nobody is then there to answer the question for a permission at which a session waits.

## Not in this change

- the sign to the server that a session is open. The server hears of the computer only when it asks
- whether the turn of a session goes on
- letting go of the works of a person who leaves
- the commands with which a session holds a work
- what a session is told at its start
- a session of a work that opens in a terminal
- cloud sessions, which take work in another way
- which computer gets a work. The server chooses
- the hook of another agent than Claude Code
- a release

## Capabilities

### New Capabilities

- `asking-while-a-session-is-open`: the companion, how long it lives, its rounds, the pause between them, and how many sessions they start.
- `hook-of-claude-code`: the commands `hivemind hook add`, `remove` and `show`, and what the hook does when a session begins.

### Modified Capabilities

- `requests-to-the-server`: the header `Retry-After`, and how often a computer asks.
- `settings-of-a-computer`: the key `concurrent`, and the modes of the files.

## Impact

- `crates/hivemind-rules`: four functions with their proofs.
- `crates/hivemind`: the command line, the settings, the run, the requests, and new modules for the hook, the settings of Claude Code, the companion, the pause and the sessions at work.
- `models/`: a fourth model, of the companions.
- `.github/workflows/checks.yml` and `proofs.yml`: the fourth model and the new functions.
- `README.md`: the commands, the setting up of a computer, the key `concurrent`, and how to stop.
