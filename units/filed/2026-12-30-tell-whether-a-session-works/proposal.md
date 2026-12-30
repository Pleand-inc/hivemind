# Tell whether a session works

## Why

A person has several sessions of Claude Code open, on one computer or on several, and looks at the web to see which work goes on and which waits for them. The web knows of such a session only that it gave a command, and when. One that has worked for an hour, one that has asked for a permission for an hour and one whose window was closed an hour ago look the same.

So the person goes to each window to look. Another person who wants to take a work over cannot tell whether somebody is at it.

## What Changes

While a session is open that a person attends, the server learns how it is:

| What the web can show | When |
| --- | --- |
| The session works | A turn goes on, or something runs in the background that Claude started |
| It asks something | Something on its screen waits for the person, such as a question for a permission or a choice |
| It waits for the next prompt | Claude ended its turn, also by an error or because the person interrupted it |
| Its process is gone | The window was closed, the process was killed, or another conversation took its place in the window |
| Last heard of at a time | Nothing came for a while: the computer sleeps, is off or has no network |

- A change reaches the server within about 15 seconds. When the computer is just taking a work at that moment, it reaches the server after that, which can be a minute later or more. While the session stays as it is, the server hears of it every 5 minutes.
- That a process is gone is told by the program that runs beside it and saw that. It is never concluded from the time that went by.
- It holds for a session at a terminal and for one with which its person talks from another device. A run of `claude -p`, a session in the background and one that `hivemind` started for a work tell nothing of this. That last one stays silent also when a person resumes it at a terminal after its work ended.
- After `/clear`, `/resume` and `/branch` the signs are those of the conversation that is in the window.
- The server gets the id of the session and one word. It gets nothing that was written, no folder and not what a session asks.
- `"signs": false` in the settings turns it off for the computer, and `hivemind hook remove` ends it with everything else.
- `hivemind hook show` prints a line more: when the last sign was sent, and what became of it.
- Whoever has the hook gets this with the new version of the program and gives no command. It is on without a word in the settings.

## What it costs

- The server learns when a session is worked with, for each session that a person has open, also for one that has nothing to do with a work of the record. What a server is asked to keep is the last state alone.
- Each open session looks at the list of sessions of Claude Code, `claude agents --json`, every 10 seconds. The open sessions of a computer share what one of them read. So the program of the list runs about 12 times a minute at most, whatever the number of sessions is. When it fails, or when the sessions are in different folders of Claude Code, they share nothing, and it runs up to 6 times a minute for each. One run took 0.06 seconds, 0.08 seconds of the time of a processor, and 110 megabytes while it ran.
- A program that Claude started in the background and that goes on, such as a server for development, makes the session one that works, although Claude waits for its person.
- A state that lasts less than 10 seconds can stay unseen.
- `hivemind` of an earlier version refuses settings that hold `signs`.

## What speaks against it

- Claude Code can notify the person itself, at the terminal and on a phone. That reaches the person of the session, and nobody who looks at the web.
- Whether a session holds a work, and what it said last on it, stands on the web already.

## Not in this change

- the part of the server: until it knows the request, the web shows what it shows today, and each open session sends one request a minute that is refused
- a state of a session that `hivemind` started for a work. Its heartbeats say that it lives, as before
- what a session asks, and an answer to it on the web
- a notification of the person
- letting go of works because a session is silent or gone
- agents other than Claude Code, unless their list has the same form
- a release

## Capabilities

### New Capabilities

- `telling-whether-a-session-works`: when the companion of a session tells how the session is, from where it knows that, which sessions it holds for, and how it is turned off.

### Modified Capabilities

- `requests-to-the-server`: the request `POST /sessions/<session>/sign`, and what a server does with it.
- `asking-while-a-session-is-open`: the companion of a session that ended tells that end before it ends itself.
- `hook-of-claude-code`: `hivemind hook show` prints the line `signs`, and `hivemind hook add` says that the server learns how the sessions are.
- `settings-of-a-computer`: the key `signs`.

## Impact

- `crates/hivemind`: the companion, the reading of the list, a module for the signs, one request more, one key of the settings, one line of `hivemind hook show`.
- `README.md`: what the web can show, what leaves the computer, what is kept on it, and how it is turned off.
- A server: one request more to answer. One from before this change goes on as it is.
