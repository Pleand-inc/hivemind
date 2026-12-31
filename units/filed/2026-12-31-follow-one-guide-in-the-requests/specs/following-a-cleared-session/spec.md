# following-a-cleared-session

## Purpose

States how the works that a session of Claude Code holds pass on to the one that follows it after `/clear`, and what the later session is told of it.

A person gives `/clear` at the prompt, or `/new` or `/reset`, which are other names of it. Claude Code ends the session, and begins another one with a new id and an empty conversation in the same process. It runs its hooks of the event `SessionEnd` with `"reason":"clear"` in their input and the id of the earlier session, waits for them, and then runs those of the event `SessionStart` with `"source":"clear"` and the id of the later one. Nothing in the input of the second names the earlier session. When a second `/clear` is given while the hook of the first start still runs, Claude Code runs the hook of the end for the session in between and ends the one that runs. The earlier conversation stays, and a person can resume it under its id, at the same terminal or at another one.

The hook is `hivemind hook run`, as the spec `hook-of-claude-code` has it in the settings of Claude Code for both events. A session that a person opened is one for which the hook starts a companion, or finds one there. The record of a work names a session as the spec `holding-work` says it. A following is the request `PATCH /sessions/<session>` with the earlier sessions of the spec `requests-to-the-server`, which says what the server does with it. The reminder, its line T and its line for works that were not read are those of the spec `telling-a-session-its-works`. The settings and the key are those of `settings-of-a-computer`.

A note is a file in the folder `~/.hivemind/cleared`. It stands for one session that was cleared, and for the process in which that was.

In the scenarios the settings are complete, a key is set, and the server is one that the test starts. S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, R is `1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15` and U is `5e8a3b1d-72c4-4d09-b6f3-0a9c8d7e6f21`. A person opened S at a terminal, and no record names one of the three. "S is cleared" means that the hook runs with S in `CLAUDE_CODE_SESSION_ID` and with `{"hook_event_name":"SessionEnd","reason":"clear"}`, and "R begins after `/clear`" that it runs with R there and with `{"hook_event_name":"SessionStart","source":"clear"}`, both with the other fields that Claude Code gives and for the same process, unless a scenario says otherwise.
