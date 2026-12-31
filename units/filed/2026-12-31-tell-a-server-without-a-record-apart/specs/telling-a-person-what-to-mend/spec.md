## MODIFIED Requirements

### Requirement: The notice says what happened and what to do

The notice is one line. It gives the time in UTC at which the hook met the cause, in the form `2026-12-30T03:12:05Z`, and says that `hivemind` did not reach the record of works, that this session does not know its works, and that others do not see what it begins. After that it says what the cause is, and what the person can do. The cause is the one that the reminder names. It is one also when two are there: without a settings file and without a key it is the settings file.

| Cause | What the notice names | What it says that the person can do |
| --- | --- | --- |
| There is no settings file | The path of the file | Write it as the `README.md` of `hivemind` says, or take the hook out with `hivemind hook remove` |
| The settings cannot be read or used | The path of the file, and where one is, the key in it that is at fault or the cause that the system gives | Correct the file |
| No key is set, or the file of the key cannot be read or holds none | The path of the file, and the cause that the system gives, where one is | Set the key with `hivemind key set` and a pipe before it |
| The server answered with 401 | The status, and that the server does not take the key | The same |
| The server said that it keeps no record of works | The path of the settings file, and that the server at the address in it keeps no record of works | Write `"remind": false` into it |
| The server answered with 404 without saying so, or with a status from 300 to 399 | The status, the path of the settings file, and that no record of works stands at the address in it | Correct `server` there |
| `CLAUDE_CODE_SESSION_ID` holds no id | The name of the variable | Install the newest release of `hivemind`, which may know this version of Claude Code |
| The records of two works name the session | The identifiers of the two works | Begin a new session |
| The records of works on the computer cannot be listed | The path of the folder, and the cause that the system gives | Make it a folder that the person can read |

A status stands behind the sentence that it belongs to, and never in its place.

#### Scenario: The key is not taken

- **WHEN** the server answers with 401 at 03:12:05 UTC on 2026-12-30, and the hook runs for S
- **THEN** the notice is the line

```
At 2026-12-30T03:12:05Z hivemind did not reach the record of works. This session does not know its works, and others do not see what it begins. The server does not take the key of this computer (status 401). Set the one that the server gave it: <a command that prints the key> | hivemind key set
```

#### Scenario: No record at the address

- **WHEN** the server answers with 404, and in other cases with 301, with 307 and with 308 and an address, and the hook runs for S
- **THEN** the notice says that no record of works stands at the address in the settings file, with the path of that file and the status behind that sentence, then says `Correct "server" there.`, and holds neither `remind` nor `hivemind key set`

#### Scenario: A server that keeps no record

- **WHEN** the server answers with 404 and `{"error":{"code":"no-record","message":"This server keeps no works."}}`, and the hook runs for S
- **THEN** the notice says that the server at the address in the settings file keeps no record of works, holds the path of that file and `"remind": false`, and holds neither `Correct` nor `This server keeps no works`

#### Scenario: No settings file

- **WHEN** there is no settings file, and the hook runs for S
- **THEN** the notice holds the path of that file, `README.md` and `hivemind hook remove`, and says that the file is not there

#### Scenario: Settings that cannot be used

- **WHEN** the settings hold `"takes":true` beside the other keys, in other cases have no `server`, have `"true"` as `take`, end after a comma, and cannot be read, and the hook runs for S
- **THEN** each notice holds the path of the settings file and says that it is to be corrected, the first three hold `takes`, `server` and `take`, and the last one the cause that the system gives

#### Scenario: No key

- **WHEN** no key is set, in another case the file of the key is empty, and in a third it cannot be read, and the hook runs for S
- **THEN** each notice holds the path of the file of the key and `| hivemind key set`, and says that no key is set in the first case, that the file holds none in the second, and the cause that the system gives in the third

#### Scenario: Neither settings nor a key

- **WHEN** neither the settings file nor a key is there, and the hook runs for S
- **THEN** the notice and the reminder both name the settings file, and neither names the file of the key

#### Scenario: The cause in the notice and in the reminder

- **WHEN** the settings hold `"takes":true` beside the other keys, in other cases no key is set, the server answers with 401, with 404, with 307, and with 404 and the code `no-record`, `CLAUDE_CODE_SESSION_ID` is not set, the records of two works name S, and a file stands in the place of the folder of the records, and the hook runs for S
- **THEN** the notice and the reminder both hold `takes`, the path of the file of the key, `401`, `404`, `307`, `keeps no record of works`, `CLAUDE_CODE_SESSION_ID`, the identifiers of the two works, and the path of the folder, in turn

#### Scenario: How each notice begins

- **WHEN** there is no settings file, in other cases no key is set, the server answers with 404, `CLAUDE_CODE_SESSION_ID` is not set, and the records of two works name S, and the hook runs for S
- **THEN** each notice begins with `At `, a time in UTC between the begin and the end of the hook, and ` hivemind did not reach the record of works. This session does not know its works, and others do not see what it begins. `

#### Scenario: A session that is not known

- **WHEN** `CLAUDE_CODE_SESSION_ID` is not set, in another case is `x`, in a third the records of two works name S, and in a fourth the folder of the records cannot be read, and the hook runs for S
- **THEN** the notice says in the first two cases that `CLAUDE_CODE_SESSION_ID` holds no id and that the newest release of `hivemind` may know this version of Claude Code, in the third that the records of the two works, with both identifiers, name the session, and that a new one is to be begun, and in the fourth that the folder could not be read, with its path and the cause that the system gives, and that it is to be one that the person can read

#### Scenario: One line

- **WHEN** the settings hold a key whose name is `takes`, a line feed, the byte `1B` and `[2K`, and the hook runs for S
- **THEN** the notice is one line and holds no byte `1B`
