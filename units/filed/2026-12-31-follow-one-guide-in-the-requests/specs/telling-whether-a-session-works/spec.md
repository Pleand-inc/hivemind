# telling-whether-a-session-works

## Purpose

States how a server learns that a session of Claude Code which a person attends lives, whether it works, asks something or waits for its person, and that its process is gone: when the companion of the session sends a sign, what the sign says, where the companion knows it from, and how a person turns the signs off.

A person attends a session that they opened at a terminal, and one with which they talk through a bridge, such as an app on another device. The companion is that of the spec `asking-while-a-session-is-open`, which has the round and the look every 10 seconds, and the hook of the spec `hook-of-claude-code` decides which sessions get one. A sign is the request `PATCH /sessions/<session>` with a state of the spec `requests-to-the-server`, which says what a server does with it. A sign was taken when the server answered it with a status from 200 to 299. The settings and the key are those of `settings-of-a-computer`, the record of a work is that of `taking-work`, and the hold of a work by a session is that of `holding-work`.

The list is what the program prints that `sessions` in the settings names, `claude agents --json` without it. For Claude Code it is a list in JSON with an object for each session, in which `pid` is the number of its process, `sessionId` the id of the session and `status` one of three words. `busy` says that a turn goes on or that something runs in the background that Claude started, `waiting` that something on the screen waits for the person, such as a question for a permission, and `idle` that the session waits for the next prompt.

In the scenarios the settings are complete, `take` is `false`, a key is set, the server and the program of the list are ones of the test, the server answers each sign with 204, S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, R is the session `3a9c51de-7b1f-4a86-9d0e-5c2b8f7e6a14`, S is open with a companion, its process is one of the test that goes on, the list names that process with S and `idle`, and no record names either, unless a scenario says otherwise. A scenario of another spec that counts the requests of a companion, or that says the server gets none, holds with `"signs": false`.

## MODIFIED Requirements

### Requirement: The companion tells what the list says of its session

The companion sends a sign for the session that the list names with the process of the companion. The word of the list gives the state of the sign:

| `status` in the list | `state` in the sign |
| --- | --- |
| `busy` | `working` |
| `waiting` | `asking` |
| `idle` | `idle` |
| Another word, or none | `unknown` |

#### Scenario: Each word

- **WHEN** the list names the process of S with `busy`, `waiting`, `idle`, `resting`, `7` and without `status`, each in a case of its own
- **THEN** the first sign of S has the body `{"state":"working"}`, `{"state":"asking"}` and `{"state":"idle"}` in the first three cases, and `{"state":"unknown"}` in the others

#### Scenario: Other entries of the list

- **WHEN** the list names R with `busy` and another process before S, an entry with a `state` and no `pid`, one with a `pid` and no `sessionId`, and `7`
- **THEN** the server gets a sign of S with `{"state":"idle"}` and none of R
