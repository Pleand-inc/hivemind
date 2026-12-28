# Spec Delta

## Purpose

States how the session of a work tells the server how far the work is, with the commands `hivemind work link`, `hivemind work complete` and `hivemind work fail`.

The commands are these three. The work, its identifier, its steps, their order and the form of an address are those of the spec `requests-to-the-server`, a run and a record those of `taking-work`, the session and the text that names the commands to it those of `sessions-of-a-work`, and the settings and the key those of `settings-of-a-computer`. A step waits while the spec `requests-to-the-server` has the computer send it again.

In the scenarios the settings are complete, a key is set, the server is one that the test starts and takes each step, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, whose session a run started and told and whose watcher, that of the spec `watching-a-session`, was ended by the signal 9, and P is the address `https://code.example/ada/engine/pull/12`, unless a scenario says otherwise.

## MODIFIED Requirements

### Requirement: A command says how it ended

A command ends with 0 when the server took its step, and prints nothing then. It ends with 1 when the server did not take it, and writes a line to its standard error that says what happened. Its standard output is empty each time.

#### Scenario: The server took the step

- **WHEN** each of the three commands runs for W, each in a case of its own
- **THEN** it ends with 0, and both of its outputs are empty

#### Scenario: The server did not take the step

- **WHEN** the server answers the step of `hivemind work link` with 500, in another case with 401, and in a third cannot be reached
- **THEN** the command ends with 1, its standard output is empty, and its standard error holds the identifier of W, tells the three apart, and says that the step is kept, that `hivemind` tells it later, and that the command need not be run again

#### Scenario: The server does not count the work as one of this computer

- **WHEN** the server answers the step of `hivemind work complete` with 409, and in another case with 404
- **THEN** the command ends with 1, its standard output is empty, and its standard error says that the server does not count W as a work of this computer, and does not say that the step is told later

### Requirement: A command needs no more of the settings than the server

A command tells its step also while `take` is not `true`, and while the folder for sessions does not exist. The taking is about new work, and the session of this one runs. A step that waits while `take` is not `true` is told by the watcher of its session, by the next command that tells a step of its work, or by a run after the taking was turned on again.

#### Scenario: A step waits while the taking is off

- **WHEN** `take` is `false`, the server answers `hivemind work complete` for W with 500, a run starts, `take` is set to `true`, the server answers with 204, and another run starts
- **THEN** the first run sends no request, and the second tells `work-completed` of W

#### Scenario: A step waits at a watcher while the taking is off

- **WHEN** `take` is `false`, the watcher of W lives, the server answers `hivemind work complete` for W with 500 and answers with 204 after it, and no run and no command follows
- **THEN** the server gets `work-completed` of W a second time within 75 seconds

#### Scenario: The taking was turned off

- **WHEN** the session of W was started, `take` is set to `false`, in another case is taken out, and in a third the folder of the settings is removed, and `hivemind work link` runs with W and P
- **THEN** the server gets `pull-request-opened` with P each time, and the command ends with 0
