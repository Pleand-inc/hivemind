# Spec Delta

## Purpose

States how the session of a work that was handed over tells the server how far the work is, with the commands `hivemind work link`, `hivemind work complete` and `hivemind work fail`.

The commands are these three, each with the identifier of a work. `hivemind work complete` with the name of a work is a command of the spec `holding-work`, and of the requirements here only the one on an identifier that the computer does not know speaks of it. The work, its identifier, its name, its steps, their order and the form of an address are those of the spec `requests-to-the-server`, a run and a record those of `taking-work`, the session and the text that names the commands to it those of `sessions-of-a-work`, and the settings and the key those of `settings-of-a-computer`. A step waits while the spec `requests-to-the-server` has the computer send it again.

In the scenarios the settings are complete, a key is set, the server is one that the test starts and takes each step, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, whose session a run started and told and whose watcher, that of the spec `watching-a-session`, was ended by the signal 9, and P is the address `https://code.example/ada/engine/pull/12`, unless a scenario says otherwise.

## MODIFIED Requirements

### Requirement: A command tells an identifier that it does not know

For an identifier of which the computer holds no record, and for a word that is no identifier, a command keeps nothing, sends nothing, ends with 1, and says in its standard error that this computer holds no such work. For the name of a work, `hivemind work link` and `hivemind work fail` do the same and say in its place that they take the identifier of a work that was handed over, and with which commands a session notes the branch of a work that has a name, gives it back and completes it. `hivemind work complete` takes the name of a work as the spec `holding-work` says.

#### Scenario: A work that is not here

- **WHEN** each of the three commands runs with an identifier that no run took, and with `../settings`
- **THEN** it ends with 1, its standard error holds the word that it was given and says that this computer holds no such work, the server gets no request, and no file is written for that word

#### Scenario: The name of a work

- **WHEN** a session runs `hivemind work fail move-the-button`, and in another case `hivemind work link move-the-button` with P
- **THEN** the command ends with 1, its standard error holds `move-the-button`, says that the command takes the identifier of a work that was handed over, holds `hivemind work note`, `hivemind work release` and `hivemind work complete`, and does not say that this computer holds no such work, the server gets no request, and no file is written for that word
