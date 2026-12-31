# sending-a-check

## Purpose

States how a person or a session has another computer of an organization run a command on the code of a checkout: what is sent, how the end comes back, and what happens when no computer runs it. The spec `checks-of-an-organization` says what the other computer does with it.

A **check** is a command that is run on the code of a repository. The **checkout** is the repository of git in whose folders `hivemind check run` was given, from its root on. A **part** is a path within the checkout, `.` for the checkout itself, with the commit to run there. The settings and the key are those of the spec `settings-of-a-computer`, and the rules on the address, the key, the proxy, redirects, the certificate and the 10 seconds those of `requests-to-the-server`, which hold for each request of this spec.

A request **fails** when no answer to it comes, and when its answer has a status of 500 or above.

In the scenarios the settings are complete, a key is set, the checkout has the remote `origin` at `git@forge.example:acme/engine.git`, which holds the branch `main` with the commit A that the checkout has out, and nothing in it was changed. The server is one that the test starts. It takes the check with 201, and tells of it, one after the other, that it waits, that it runs on `studio`, and that it ended with 0 and the output `all passed`. The command is `hivemind check run --organization Acme -- make test`, unless a scenario says otherwise.

## Requirements

### Requirement: `hivemind check run` sends its command with `PUT /checks/{id}`

The command sends `PUT /checks/{id}?organization={organization}` with an identifier that it makes, a UUID, and the organization as `--organization` gives it. The body is an object with these fields and no other:

| Field | Value |
| --- | --- |
| `repository` | The last part of the path in the address of the remote `origin`, without `.git` at its end |
| `command` | The words after `--`, each as it was given |
| `parts` | The parts, the one with the path `.` first |
| `bundle` | The bundle in Base64, or `null` |
| `endsAfterSeconds` | What `--ends-after` gives, a whole number from 1 to 3600, and 3600 without it |

The other computer runs the command at the root of the checkout, whatever folder of it the command was given in. The server took the check when it answers with a status from 200 to 299. When the request fails, the same request is sent again after 5 seconds, 3 times in all.

#### Scenario: A check is sent

- **WHEN** the command is given in the folder `src/parts` of the checkout, with `--organization "Lifts & Sons"`, `--ends-after 60` and the command `make -k test "a b" --organization x`
- **THEN** the server gets one `PUT`, for a UUID and with `Lifts & Sons` as the organization, and its body holds `engine`, the six words as they were given, the part `.` at A, `null` as the bundle and 60, and nothing else

#### Scenario: Addresses of a remote

- **WHEN** `origin` is at `https://forge.example/acme/engine`, at `https://forge.example/acme/engine.git/`, at `forge.example:engine.git` and at `/srv/repositories/engine.git`, each in a run of its own, and `--ends-after` is not given
- **THEN** each check has the repository `engine` and 3600 as `endsAfterSeconds`

#### Scenario: The server is away for a moment

- **WHEN** the server closes the first connection without an answer, answers the second `PUT` with 503 and the third with 200
- **THEN** the three have the same identifier and the same body and came 5 seconds apart, and the command ends as the check did

### Requirement: The code is what the checkout holds, and the checkout stays as it is

The commit of a part is the one that its repository has out when nothing in it was changed. Else it is a commit that `hivemind` makes on that one, with each changed, new and deleted file of the repository as it stands in its folder, but for the files that git ignores. The commit names `hivemind` as its author and no person. Each repository within the checkout that has a commit out and that git does not ignore, such as a submodule, is a part of its own.

No file, no branch, no index, no object and no setting of a repository of the checkout changes, and no folder that `hivemind` made is there when it ended.

#### Scenario: What was not committed

- **WHEN** a file was changed and staged, a second one changed, staged and changed once more, a third one deleted, a fourth one is new, `ignored.txt` is new and stands in `.gitignore`, a file was made executable, and the check is run by a second computer that has A
- **THEN** its folder holds the first two as they are in the folder of the checkout, not the third, the fourth, not `ignored.txt`, and the last one is executable

#### Scenario: A change right after a commit

- **WHEN** a file is changed to another text of the same length within the second in which git wrote its index
- **THEN** the commit of the part holds the new text

#### Scenario: The checkout after a check

- **WHEN** the checkout is as in the scenario "What was not committed", and a file was changed in its submodule `parts`
- **THEN** in the checkout and in `parts` the files, the output of `git status --porcelain=v2`, the bytes of the index, the branches, the settings and the names of the objects are the same before the command and after it, and the temporary folder holds nothing of `hivemind`

#### Scenario: Repositories within the checkout

- **WHEN** the checkout has the submodules `rules`, which has out a commit that its remote has, `parts`, in which a file was changed, with a submodule `deep` of its own, and `empty`, which was not checked out, and the folders `tool`, a clone that is no submodule, and `cache`, a clone that `.gitignore` names
- **THEN** the parts are `.`, `parts`, `parts/deep`, `rules` and `tool`, the last three with the commits that they have out, and a second computer that has the checkout with its submodules, without the change and without `tool`, finds the changed file in `parts` and the file of `tool`

#### Scenario: Who made the commit

- **WHEN** the person has a name and an address in the settings of git, `commit.gpgSign` is `true`, a file was changed, and the check is sent
- **THEN** the commit in the bundle has the author and the committer `hivemind`, holds neither the name nor the address of the person, is not signed, and has A as its one parent

### Requirement: The bundle holds the commits that the remote lacks

The bundle holds each part whose commit no branch of the remote `origin` of its repository holds, with the commits that lead to it from those branches. The branches are those that the remote has at that moment. A branch counts with the commit that the remote has there when the repository has that commit, and else with the one that the repository knows of it. When each commit is held so, the bundle is `null`. The other computer may lack a repository within the checkout that has no remote `origin`, and one that the commit does not name which the repository around it has out: for these the bundle holds all that leads to their commit.

#### Scenario: Commits that were not pushed

- **WHEN** the checkout has out a commit C on a commit B on A, and nothing was changed
- **THEN** the part `.` has the commit C, the bundle needs A and holds B and C alone

#### Scenario: A branch that the remote does not have any more

- **WHEN** B was pushed to the branch `move`, which another person then deleted at the remote, and the checkout still knows `origin/move`
- **THEN** the bundle holds B

#### Scenario: A branch that went back at the remote

- **WHEN** B was pushed to the branch `move`, which another person then set to A at the remote, and the checkout still knows `origin/move` at B
- **THEN** the bundle holds B

#### Scenario: A branch that went on at the remote

- **WHEN** another person pushed a commit to `main` that the checkout does not have, and the checkout has A out
- **THEN** the bundle is `null`

#### Scenario: Several repositories

- **WHEN** a file was changed in the checkout and one in `parts`, a repository within it without a remote
- **THEN** one bundle holds the commits of both, with the first commit of `parts`, and a second computer runs the check on both

### Requirement: The end of the command is the end of the check

After the server took the check, the command asks for it with `GET /checks/{id}` every 5 seconds until it is over. Its standard error says once each that the check waits, on which computer it runs, and how it ended. When the check ended, the command writes the output of the check to its standard output and nothing else, and ends with the exit status of the check. A check that ended without one, because its time was over or its output too large, gives 124.

A `GET` whose answer tells no state of the check, because it failed or has another status or another form, is passed over, and the next one comes 5 seconds later. An answer with 404 is not passed over.

#### Scenario: A check that passed

- **WHEN** the command runs
- **THEN** each `GET` comes 5 seconds after the request before it, the standard output is `all passed`, the command ends with 0, and its standard error names once each the waiting, `studio` and the status 0

#### Scenario: A check that failed

- **WHEN** the check ended with 3 and the output `one test failed` with a line feed at its end
- **THEN** the standard output has these bytes alone, the command ends with 3, and its standard error names the status 3

#### Scenario: A check without an exit status

- **WHEN** the check ended with `null` as its exit status
- **THEN** the command writes the output, ends with 124, and its standard error says that the check was ended

#### Scenario: Answers that tell no state

- **WHEN** the server closes one connection of a `GET` without an answer, answers the next ones with 503, with 429 and with `{}`, and then tells the end
- **THEN** the command ends as the check did

### Requirement: Without another computer that ran the command it ends with 75

The command ends with 75 and a line on its standard error that says why, and writes nothing to its standard output, when no exit status of the check came back:

| What happened | What the command does before it ends |
| --- | --- |
| There is no key, the settings are not complete, the folder is in no repository, the repository has no commit or no remote `origin`, its name has another form than the server takes, or git cannot make the commit, as with a new folder that is a repository without a commit | It sends nothing |
| The remote did not tell its branches within 30 seconds | It sends nothing |
| There are more than 20 parts, or a bundle of more than 3,000,000 bytes | It sends nothing |
| The server refused the check, with a status from 300 to 499 | It sends nothing more |
| The 3 requests of the sending failed | It cancels the check |
| The check waits for 2 minutes and no computer runs it | It cancels the check |
| No answer to a `GET` told a state for 10 minutes | It cancels the check |
| The check was returned, is lost, was canceled by another, or is not there any more | It sends nothing more |

To cancel is one `PATCH /checks/{id}` with `{"state":"canceled"}`. When that request fails, a further line on the standard error says that the check can go on at the other computer. The line for a refusal says what the person can do about `no-computer`, `no-database`, `unknown-organization`, `ambiguous-organization`, with the identifiers that the server gave, and `too-large`, and holds the code of any other. No line holds the key or a word of the command.

#### Scenario: Nothing is sent

- **WHEN** the command is given without a key, without settings, in a folder without a repository, in a repository without a commit, in one without a remote, in one whose remote is at `/srv/a b.git`, in one with a new folder that is a repository without a commit, in one whose remote is not there, in one with 20 submodules, and in one with a new file of 3,100,000 bytes that cannot be compressed, each in a run of its own
- **THEN** each run ends with 75, its standard output is empty, its standard error holds a line of its own, and the server gets no request

#### Scenario: A remote that stays silent

- **WHEN** the remote takes the connection and says nothing for 30 seconds
- **THEN** the command ends with 75, no process that it started is left, and the server gets no request

#### Scenario: The server refuses

- **WHEN** the server answers the `PUT` with `no-computer`, `no-database`, `unknown-organization`, `ambiguous-organization` and two identifiers, `too-large` and `no-form`, each in a run of its own
- **THEN** each run ends with 75 after that one request, its standard output is empty, and its line names `hivemind check take`, the database, the organization `Acme`, the two identifiers, 3,000,000 bytes and `no-form`, in this order, and neither the key nor `make`

#### Scenario: Nobody comes for the check

- **WHEN** the server tells for 2 minutes that the check waits
- **THEN** the server gets `canceled` once, and the command ends with 75 and a line that names the 2 minutes

#### Scenario: The server does not take the check

- **WHEN** the server closes each connection of a `PUT` without an answer, and answers each with 503, each in a run of its own
- **THEN** it gets three and then `canceled`, and the command ends with 75

#### Scenario: A check that no computer finished

- **WHEN** the check was returned with `no-closed-place`, with `code-not-here` and with a reason that `hivemind` does not know, is `lost`, is `canceled`, and is answered with 404, each in a run of its own
- **THEN** each run ends with 75 and a line of its own, and the server gets no `PATCH`

#### Scenario: The server stays away

- **WHEN** the server took the check, and then answers nothing for 10 minutes, and 503 for 10 minutes, each in a run of its own
- **THEN** the command tries `canceled` once, says that the check can go on, and ends with 75

### Requirement: A signal that ends the command cancels the check

When the command gets `SIGINT`, `SIGTERM` or `SIGHUP`, it cancels the check when a request of the sending was made and the check is not over, deletes what it made, and ends with 128 and the number of the signal together, within 15 seconds.

#### Scenario: A signal while the check is not over

- **WHEN** the command gets each of the three signals while the check runs, `SIGINT` while it waits, and `SIGINT` after a `PUT` that got no answer, each in a run of its own
- **THEN** the server gets `canceled` once, the command ends with 130, 143, 129, 130 and 130, and the temporary folder holds nothing of it

#### Scenario: A signal while the server is silent

- **WHEN** the command gets `SIGINT` while a `GET` has no answer, and the `PATCH` gets none either
- **THEN** it ends with 130 within 15 seconds, and its standard error says that the check can go on

#### Scenario: A signal before the check was sent

- **WHEN** the remote does not answer, and the command gets `SIGINT`
- **THEN** it ends with 130, the server gets no request, and no process that it started is left

### Requirement: What another computer wrote is shown as text

The command writes the output of a check without control characters, but for the tab and the line feed. A name of a computer and a word of the server stand in its standard error in one line, and without control characters but for the tab.

#### Scenario: An output with commands for a terminal

- **WHEN** the output of the check holds a sequence that sets the title of a window, one that puts a text into the clipboard, a carriage return, a tab and a line feed, and the name of the computer holds the character of the number 27 and a line feed
- **THEN** neither the standard output nor the standard error holds a character of the numbers 0 to 8, 11 to 31 or 127 to 159, the tab and the line feed of the output are there, and the name stands in one line

#### Scenario: A code of the server with a command for a terminal

- **WHEN** the server refuses the check with a code that holds the character of the number 27 and a line feed
- **THEN** the standard error is one line without that character

### Requirement: The words of the check stand behind `--`

`hivemind check run` needs `--organization` with a text that is not empty, and a command behind `--` whose first word is not empty. With another form of its words it sends nothing, ends with 2, and its standard error names what is missing or wrong.

#### Scenario: Words that do not fit

- **WHEN** the command is given without `--organization`, with an empty one, without a command, with an empty first word, with a word that is no UTF-8, with `make test` without the `--` before it, and with `--ends-after` as 0, 3601, `1.5` and `x`, each in a run of its own
- **THEN** each run ends with 2, its standard error names `--organization` in the first two, the command in the next four and `--ends-after` in the last four, and the server gets no request
