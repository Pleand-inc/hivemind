# Design

## Context

- `requests.rs` sends each request of the computer with its key, follows no redirect and gives up after 10 seconds. `command_line.rs` names the commands.
- `hivemind work list` reads the settings and the key, sends one `GET` and prints the answer. The new command has the same course.

## Decisions

### A command that asks, and no kept news

- Decision: the command sends one request each time it runs.
- Reason: one read of a server is cheap, and what it prints is what the server knows at that moment.
- Rejected: the commit in the answer to a sign request, kept in a file by the companion. It reaches only computers with the hook and with `signs`, comes up to 5 minutes late, and gives the file a second reader.

### The group `branch`

- Decision: `hivemind branch show`, beside `hivemind hook show` and `hivemind work show`.
- Reason: each command of the program is a thing and an act on it, and `show` prints one thing.

### The commit is checked before it is printed

- Decision: an answer counts only when `commit` is 40 or 64 hexadecimal digits in lower case.
- Reason: a script hands the line to git. A text that begins with `-` would be read there as an option.

### 404 has a sentence of its own

- Decision: standard error tells a branch that the server does not know apart from a server that did not answer. Both end with 1.
- Reason: a script goes on in the same way after both, and a person mends the second alone.

### The names are checked on the computer

- Decision: a repository is `<owner>/<name>` of ASCII letters, digits, `.`, `_` and `-`, and neither a name nor a branch is `.` or `..`.
- Reason: a part `..` of a path would lead to another address of the server, also when it is percent-encoded.

## Scenario review

Searched: 7 requirements with 35 clauses, of which 13 were not shown or in part, and 6 behaviors.

Ended: 2026-12-31T12:53:36Z

Cut:

- The rules on the request stand in a requirement of their own, apart from its path.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| Further characters of a branch, and the key in no other part | | A branch |
| A body that comes byte by byte holds the command without a limit | "Its answer has arrived when it is whole" | A body that does not end |
| A proxy of the environment | The requirement names the proxy | A redirect and a proxy |
| The certificate | | A certificate that the system does not trust |
| An answer of many megabytes | "one of more than 1,000,000 bytes" | Answers that give no commit |
| Other statuses with a commit, further forms of a commit | | Answers that give no commit |
| Settings with a fault in a key that the command does not use | "A settings file that the commands of the spec `holding-work` cannot use, it cannot use either" | Settings that cannot be used |
| Capitals, digits and signs in the names | | A branch |
| A third word | "is one too many" | Words that do not fit |
| Further forms of an owner and of a repository, `take` that is not there, the working folder and the one for temporary files | | Words that do not fit, The taking is off, Each way in which it ends |

Asked:

- none.

Dropped:

- A process that ends before the command does. It leaves nothing behind, and the sentence says now what is meant.
- The mode of a file. A command that writes no file changes none.
