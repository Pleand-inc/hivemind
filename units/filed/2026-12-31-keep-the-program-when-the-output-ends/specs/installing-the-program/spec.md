# Installing the program

## ADDED Requirements

### Requirement: A version that came into use stays when the script ends early

When the script cannot write its output, or gets the signal `HUP`, `INT`, `PIPE` or `TERM`, after it renamed the link onto the place, it ends with a status other than 0, and the new version stays in use and whole. The version that was in use before stays on the computer too, and nothing else of the try stays. Another version can stay until the next installation that changes the version in use.

#### Scenario: An output that cannot be written

- **WHEN** `0.5.0` is in use, and the `install.sh` of `0.6.0` runs with a standard output that is closed, and in another case with one whose reader is gone while the signal `PIPE` is ignored
- **THEN** it ends with a status other than 0, `hivemind --version` at the place prints `hivemind 0.6.0`, and `~/.local` holds the link and the two files of each of the two versions alone

#### Scenario: A reader that leaves after the first line

- **WHEN** `0.5.0` is in use, the `install.sh` of `0.6.0` runs, and the reader of its standard output leaves after the first line, once with the signal `PIPE` ignored and once without
- **THEN** it ends with a status other than 0, `hivemind --version` at the place prints `hivemind 0.6.0`, and `~/.local` holds the link and the two files of each of the two versions alone

#### Scenario: A signal right after the new version came into use

- **WHEN** `0.5.0` is in use, and the `install.sh` of `0.6.0` gets the signal `HUP`, `INT`, `PIPE` or `TERM`, each in a case of its own, while the command that renames the link onto the place ends
- **THEN** the script ends with 129, 130, 141 or 143, `hivemind --version` at the place prints `hivemind 0.6.0`, and `~/.local` holds the link and the two files of each of the two versions alone
