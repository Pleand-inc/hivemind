# Spec Delta

## MODIFIED Requirements

### Requirement: The text of the start holds no word that was written on the web

The text of the start is this one, where `<identifier>` is that of the work and `<hivemind>` the full path of the running program, in single quotes:

`hivemind started this session, and nobody sits at the keyboard. It is for the work <identifier>, which a person handed over on the web. Read what the work asks with this command: <hivemind> work show <identifier>. Do the work as far as opening a pull request, and do not merge it. The person on the web learns how far the work is from the next three commands alone. For each pull request that you opened, run this one with the address of the pull request as one more word: <hivemind> work link <identifier>. At the very end, when you did what the work asks, run this one: <hivemind> work complete <identifier>. At the very end, when you did not do it, run this one in its place: <hivemind> work fail <identifier>.`

#### Scenario: A work that asks something

- **WHEN** a run of `/usr/local/bin/hivemind` starts the agent for W
- **THEN** the text is `hivemind started this session, and nobody sits at the keyboard. It is for the work 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11, which a person handed over on the web. Read what the work asks with this command: '/usr/local/bin/hivemind' work show 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11. Do the work as far as opening a pull request, and do not merge it. The person on the web learns how far the work is from the next three commands alone. For each pull request that you opened, run this one with the address of the pull request as one more word: '/usr/local/bin/hivemind' work link 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11. At the very end, when you did what the work asks, run this one: '/usr/local/bin/hivemind' work complete 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11. At the very end, when you did not do it, run this one in its place: '/usr/local/bin/hivemind' work fail 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11.`

#### Scenario: A program that was started by its name

- **WHEN** a run was started as `hivemind` through a folder of `PATH`, and in another case as `./hivemind`, and starts the agent
- **THEN** the text holds the full path of the program each time

#### Scenario: The command of the text is run

- **WHEN** the program stands in a folder with the name `it's here`, and the agent gives the command of the text to `sh`
- **THEN** the command prints what W asks

#### Scenario: The commands of the steps are run

- **WHEN** the program stands in a folder with the name `it's here`, and after the run ended the session gives to `sh` the command for a pull request with `https://code.example/ada/engine/pull/12` after it and then the command for a work that is done, and in another case the one for a work that is not
- **THEN** the server gets that pull request and then `work-completed` of W, and in the other case `work-failed`

### Requirement: The agent is not given the key

`hivemind` puts the key into no argument, no variable of the environment and no open file that the agent gets, and into nothing that a command of `hivemind work` prints. It hands the key to no other program either.

#### Scenario: What the agent gets

- **WHEN** a run in whose environment no person put the key starts the agent for W, and the agent writes down its arguments, its environment, what its open files hold, and the outputs of `hivemind work show` for W, for an identifier that no run took and for a record that is broken
- **THEN** `k-3f9a` stands in none of them, and the agent has no open file but its standard input, output and error

#### Scenario: No other program sends the requests

- **WHEN** a run waits for the answer to `POST /holds`, and in other cases a run and `hivemind work complete` for the answer to a step
- **THEN** the process that waits has no child process that it started for the request

#### Scenario: What the commands of the steps print

- **WHEN** the session of W runs `hivemind work link`, `hivemind work complete` and `hivemind work fail`, each while the server takes the step, while it answers with 401 and with 409, and while it cannot be reached
- **THEN** `k-3f9a` stands in no output of them
