# showing-the-newest-commit-of-a-branch

## Purpose

States how a person or a program on the computer reads the newest commit that the server knows of a branch. The spec `requests-to-the-server` says what the computer sends for it and which answer gives a commit.

In the scenarios the server is one that the test starts, the key of the computer is `k-3f9a`, and C is the commit `4d6973513ea24139ac4da7ba700989d3d0a00ffc`, which the server knows as the newest of `develop` of `ada/engine`.

## ADDED Requirements

### Requirement: `hivemind branch show` prints the newest commit

`hivemind branch show <owner>/<repository> <branch>` prints the commit that the server gives and the end of a line to its standard output and nothing else, and ends with 0. It needs neither a session nor a checkout.

#### Scenario: A commit that the server knows

- **WHEN** `hivemind branch show ada/engine develop` runs in a folder that is no checkout and in no session
- **THEN** its standard output is C and the end of a line, its standard error is empty, and it ends with 0

### Requirement: Without a commit the command ends with 1 and says why

When the server gives no commit, the command ends with 1, its standard output is empty, and its standard error is one line that says why. That line tells a branch of which the server knows no commit apart from an answer that did not come or cannot be read.

#### Scenario: A branch that the server does not know

- **WHEN** the server answers with 404
- **THEN** the command ends with 1, its standard output is empty, and its standard error is one line that says that the server knows no commit of this branch

#### Scenario: No answer that counts

- **WHEN** nothing listens at the address, the server sends nothing for 10 seconds, answers with 401 and with 500, and answers with 200 and `{}`, each in a case of its own
- **THEN** the command ends with 1 within 12 seconds, its standard output is empty, and its standard error is one line that says what happened and does not say that the server knows no commit

#### Scenario: Something is missing on the computer

- **WHEN** there is no settings file, and in another case no key is set
- **THEN** the command ends with 1, its standard output is empty, its standard error is one line that names the file that is at fault, and the server gets no request

### Requirement: The command needs no more of the settings than the commands on the record

The command works also while `take` is not `true`, and while the folder for sessions does not exist. A settings file that the commands of the spec `holding-work` cannot use, it cannot use either.

#### Scenario: The taking is off

- **WHEN** `take` is `false`, in another case is taken out, and in a third the folder of the settings is removed, and `hivemind branch show ada/engine develop` runs
- **THEN** it prints C and ends with 0

#### Scenario: Settings that cannot be used

- **WHEN** the settings hold a key that does not exist
- **THEN** the command ends with 1, its standard error names the settings file, and the server gets no request

### Requirement: A repository is named by its owner and its name

The command sends nothing and ends with 2 when the first word is not two names with one `/` between them, when one of the two is `.` or `..` or has another character than letters of ASCII, digits, `.`, `_` and `-`, when the name of the branch is empty, `.` or `..`, and when a word is missing, is one too many or is no Unicode. Its standard error gives the usage of the command and does not repeat what was typed.

#### Scenario: Words that do not fit

- **WHEN** the command runs with `engine`, `ada/`, `/engine`, `ada/engine/x`, `../engine`, `./engine`, `ada/..`, `ada/.`, `ada/en gine`, `a%da/engine`, `ädä/engine` and `https://code.example/ada/engine` as the repository, with the empty text, `.` and `..` as the branch, without a branch, with a third word, and with a word that is no Unicode, each in a case of its own
- **THEN** each ends with 2, its standard output is empty, its standard error gives the usage of the command and holds none of the words that were typed, and the server gets no request

### Requirement: The command leaves nothing behind and shows no key

The command writes, changes and removes no file and starts no process that goes on after it, and the key stands in no output of it.

#### Scenario: Each way in which it ends

- **WHEN** the command runs while the server gives C, while it answers with 404 and with 401, and while it cannot be reached
- **THEN** the folder that `HOME` names, the folder in which the command ran and the one for temporary files hold the same files with the same bytes as before, no process that the command started is left, and `k-3f9a` stands in no output
