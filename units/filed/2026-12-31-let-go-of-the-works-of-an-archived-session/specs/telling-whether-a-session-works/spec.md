## MODIFIED Requirements

### Requirement: The end of the process is told and not guessed

When a look finds that the process of the session is gone, the companion starts the program of the list once more. When the list names the session with no other process that is there, the companion sends a sign with `{"state":"gone"}`, once, whatever the server answers. It sends no sign after that look, and ends as the spec `asking-while-a-session-is-open` says. It tells the end only of a session for which it sent a sign before. How long a session has been silent never makes the computer send this sign.

#### Scenario: The process ends in the middle of a turn

- **WHEN** a sign with `working` was taken, and the process of S is killed with the signal 9, in another case ends by itself, and the list names it no more
- **THEN** the server gets one sign of S with `{"state":"gone"}` within 17 seconds, and nothing of S after it, and the companion is gone

#### Scenario: The session goes on in another process

- **WHEN** the process of S ends, and the list names S with another process, in another case with the process that ended alone
- **THEN** the server gets no `gone` of S in the first case and one in the other, and the companion is gone

#### Scenario: Both windows of a session are killed at once

- **WHEN** S is open in two processes with a companion each, both are killed between two looks, and the list still names both
- **THEN** the server gets `gone` of S, and both companions are gone

#### Scenario: A session that gave no sign

- **WHEN** the list never named the process of S, and the process ends
- **THEN** the server gets no request

#### Scenario: A list that does not come

- **WHEN** the process of S ends, and the program of the list ends with 1
- **THEN** the server gets no sign after that, and the companion is gone

#### Scenario: A session that says nothing for long

- **WHEN** the list gives S `busy` for 7,200 seconds, and the process is there
- **THEN** the server gets no `gone` of S

#### Scenario: The end is not taken

- **WHEN** the process of S ends, and the server answers the sign `gone` with 500, in another case not at all
- **THEN** the server got that sign once, and the companion is gone

#### Scenario: The end of a process that has a note

- **WHEN** a sign of S was taken, a note of the end of its process is there, as the spec `leaving-a-session` has it, the process ends, the one that started it goes on, and the server answers the sign `gone` with 500
- **THEN** the server gets that sign once and the leaving of S after it, and no other sign, and the companion is gone
