# Take the checks of an organization

## Why

The members of an organization have computers of different strength, and a long check, such as the tests of a repository, keeps the computer busy on which it was started while another one of the organization has nothing to do. A server can keep a line of such checks. `hivemind` asks it for works of a session alone, so no computer takes one.

A check is a command that another person wrote, on code that another person changed. Run as any other program, it could read each file, each key and each signed-in browser of the person whose computer it runs on.

## What Changes

- The new key `checks` of the settings names the repositories of organizations whose checks this computer runs, each with the folder of its checkout. Without the key the computer runs none. Only the settings file turns it on, and nothing that the server sends does.
- `hivemind check take` asks the server for one check, runs it and tells its end. While a session of Claude Code is open, its companion starts that command every 30 seconds, as it takes works, unless the computer is busy or a check is at work.
- A check runs in a closed place: a folder of its own with the code, without the network, without the other files of the person and without their keychain, their clipboard and their other programs. When the computer has no closed place, the check does not run, and the server is told so.
- The code comes from the checkout that the settings name and from what the sender added. The checkout keeps its files, its branch and its index.
- When a check is over, its folder is deleted and each process of it is ended.

## What it costs

- Each round is one more request to the server.
- A check takes the processors and the memory of the computer for as long as the server says, an hour at most. The person of the computer allowed that with the key.
- A check brings what it installs from the folders that `reads` names, or it fails: there is no network.
- On macOS nothing in the closed place reaches `127.0.0.1`, so a test that starts a server of its own fails there. On Linux it has a `127.0.0.1` of its own.
- On Linux the program `bwrap` has to be installed. Without it no check runs.
- A program in the closed place can fill the disk, and can read the folders of the operating system and of the installed programs, such as `/etc` and `/opt`. On macOS it reads there only what every user of the computer can read. On Linux it reads what the person can.
- On macOS a program of a check that leaves its group and the folder of the check can go on after the check when it is one of the operating system or changes its `HOME`. It stays in the closed place.

## What speaks against it

- A person can start the tests on another computer by SSH. That needs an account there with all its rights.
- A runner of a hosted service needs no computer of the organization. It costs money for each minute, and it runs what was pushed alone.

## Not in this change

- to send a check, which comes in a unit of its own
- a check that needs the network or a database
- a program for Windows
- a line in `hivemind hook show` about the checks
- a release

## Capabilities

### New Capabilities

- `checks-of-an-organization`: how a computer takes a check, what the check can reach, and what the server is told.

### Modified Capabilities

- `settings-of-a-computer`: the key `checks`.

## Impact

- `crates/hivemind`: the command line with `hivemind check take`, the settings, the companion, and new modules for the line of the checks, the code of a check and the closed place.
- `.github/workflows/checks.yml`: `bwrap` on Linux, and the new tests.
- `README.md`: the command, the key `checks` with what it opens, and `bwrap`.
