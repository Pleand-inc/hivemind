# Spec Delta

## Purpose

States what `hivemind work take` does: when it asks the server for a work, in which order it records the work, starts the session and tells the server, and what it does after a run that was stopped.

A run is one start of `hivemind work take`. The requests, the work, its identifier, its hold and its steps are those of the spec `requests-to-the-server`, the agent and its session those of `sessions-of-a-work`, and the settings and the key those of `settings-of-a-computer`. A record is what the computer keeps of one work, in `~/.hivemind/works/`.

In the scenarios the settings are complete and turn the taking on, a key is set, the server and the agent are ones that the test starts, the agent starts a session whose process goes on and is found, and ends with 0, nothing is said of what the watcher of the spec `watching-a-session` sends, and W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, which the server gives with a hold of 300 seconds, unless a scenario says otherwise.

## MODIFIED Requirements

### Requirement: A run says how it ended

A run ends with 0 when it started a session and the server took the step, or when the server had no work, and in both cases each watcher that the run had to start was started. It ends with 1 otherwise. It prints the identifier of the work for which it started a session as one line on its standard output, and nothing else there. For each other end, for a step that the server did not take and for a watcher that was not started, it writes a line to its standard error that says what happened. A watcher that ended before it watched its session was not started. No line holds the key.

#### Scenario: A session was started

- **WHEN** a run starts a session for W, and the server takes the step
- **THEN** the run ends with 0, and its standard output is the identifier of W and a line end

#### Scenario: No work

- **WHEN** the server has no work
- **THEN** the run ends with 0, its standard output is empty, and its standard error says that the server has no work for this computer and does not hold the key

#### Scenario: The start failed

- **WHEN** the agent ends with 1
- **THEN** the run ends with 1, its standard output is empty, and its standard error holds the identifier of W and `agent-failed`, and not the key

#### Scenario: The server did not take the step

- **WHEN** the session of W was started, and the server answers its step with 500
- **THEN** the run ends with 1, its standard output is the identifier of W and a line end, and its standard error says that `hivemind` tells the step later, and does not hold the key

#### Scenario: The server gave the work to another computer

- **WHEN** the session of W was started, and the server answers its step with 409, and in another case with 404
- **THEN** the run ends with 1, its standard output is the identifier of W and a line end, and its standard error says that the server does not count W as a work of this computer, and neither says that the step is told later nor holds the key

#### Scenario: The watcher was not started

- **WHEN** the agent removes the file of the program `hivemind` that the run is, in another case `~/.hivemind/sessions` cannot be written, and the agent starts its session and ends with 0
- **THEN** the server gets `session-started` of W and the session goes on, the run ends with 1, its standard output is the identifier of W and a line end, and its standard error says that nothing watches the session of W, and does not hold the key

#### Scenario: The server gave no work that can be read

- **WHEN** the server cannot be reached, answers `POST /holds` with 401, with 500, or with a body that is no JSON, each in a run of its own
- **THEN** each run ends with 1, its standard output is empty, and its standard error tells the four apart and does not hold the key
