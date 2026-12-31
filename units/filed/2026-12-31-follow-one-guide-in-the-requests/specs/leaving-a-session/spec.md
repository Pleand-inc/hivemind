# leaving-a-session

## Purpose

States when `hivemind` tells the server that a person left a session of Claude Code, so that the server lets go of the works that the session holds, and what the person reads when that could not be told.

A person leaves a session by ending it at its prompt, such as with `/exit`, with Ctrl+C or Ctrl+D pressed twice, or with `/background`, which goes on under a new id. Claude Code then runs its hooks of the event `SessionEnd` with `"reason":"prompt_input_exit"` in their input, and waits for them before its process ends. A closed terminal, a signal, `claude stop` and the end of `claude -p` bring the reason `other`, `/clear` brings `clear`, and `/resume` inside a session brings `resume`. A process that is killed with the signal 9, and a computer that is turned off or sleeps, bring no event. After a leaving the session can be resumed, and has the same id then.

The hook is `hivemind hook run`, as the spec `hook-of-claude-code` has it in the settings of Claude Code. Claude Code shows the standard error of a hook of this event to the person at the terminal when the hook ends with another status than 0, and passes over everything else that it prints. The leaving is the request `PATCH /sessions/<session>` with the state `left` of the spec `requests-to-the-server`, which says what the server does with it. A session that a person opened is one for which the hook starts a companion at its start. The record of a work names a session as the spec `holding-work` says it. The settings and the key are those of `settings-of-a-computer`.

In the scenarios the settings are complete, a key is set, the server is one that the test starts and answers a leaving with 204, S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened at a terminal, whose id is `CLAUDE_CODE_SESSION_ID` and which no record names, and the input of the hook is `{"hook_event_name":"SessionEnd","reason":"prompt_input_exit"}` with the other fields that Claude Code gives, unless a scenario says otherwise.

## MODIFIED Requirements

### Requirement: The server is told when a person leaves a session

When the input of the hook says `SessionEnd` and `prompt_input_exit`, the hook sends one leaving for the session that `CLAUDE_CODE_SESSION_ID` names. It does so for each session that a person opened, because the computer does not know whether the session holds a work. When the server took the leaving, the hook ends with 0 and prints nothing.

#### Scenario: A person leaves

- **WHEN** the hook runs for S, once while the server gives S a work as `yours` and once while it gives none
- **THEN** the server gets each time one `PATCH` at `/hivemind/sessions/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` with the body `{"state":"left"}`, and the hook ends with 0, with an empty standard output and an empty standard error

#### Scenario: A session that had `/clear`

- **WHEN** the hook runs for the process of S with another id in `CLAUDE_CODE_SESSION_ID`
- **THEN** the server gets one leaving, for that id, and none for S

#### Scenario: A session through a bridge

- **WHEN** the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=0` for a process with the argument `--sdk-url`
- **THEN** the server gets one leaving for S
