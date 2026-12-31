# telling-a-person-what-to-mend

## Purpose

States what a person reads on the screen of Claude Code when the hook of `hivemind` could not read the record of works for a session at its start, and the person has to mend something before it can.

The hook is `hivemind hook run`, which runs at each start of a session as the spec `hook-of-claude-code` says. There it asks the server with `GET /works` which works the session holds. What the session itself is told, also when the works were not read, is in the spec `telling-a-session-its-works`, whose text for the session is the reminder. The record, `GET /works` and the statuses of its answer are those of the spec `requests-to-the-server`, and the settings and the key are those of `settings-of-a-computer`. A session that a person opened is one for which the hook starts a companion, or finds one there. The record of a work names a session as the spec `holding-work` says it.

The notice is the line for the person. The hook hands it to Claude Code in the field `systemMessage` of the object that it prints. Claude Code shows it on the screen, does not give it to the session, and keeps it in the conversation: when the session is resumed, the screen shows the notices of its earlier starts again.

In the scenarios the settings are complete with `https://work.example/hivemind` as the address, a key is set, the server is one that the test starts, S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened at a terminal, whose id is `CLAUDE_CODE_SESSION_ID` and which no record names, the companion of S begins, and the input of the hook is `{"hook_event_name":"SessionStart","source":"startup"}`, unless a scenario says otherwise. The settings file is `~/.hivemind/settings.json`.

## Requirements

### Requirement: A person is told what keeps a session from the record until it is mended

The hook gives the notice at a start of a session that a person opened in two cases: when something on the computer kept it from asking the server for the works, and when the answer of the server says that it does not take the key or that no record of works stands at the address. The hook ends with 0, and its standard error is empty. The reminder of the session is the one that it is without the notice.

#### Scenario: The computer cannot ask

- **WHEN** there is no settings file, in other cases the settings hold a key that does not exist, no key is set, `CLAUDE_CODE_SESSION_ID` is not set, the records of two works name S, and the folder of the records cannot be read, and the hook runs for S
- **THEN** it ends each time with 0, its standard error is empty, its output holds the notice, and the server gets no request

#### Scenario: The server does not take the key or keeps no record

- **WHEN** the server answers `GET /works` with 401, in another case with 404, and in a third with 307 and an address, and the hook runs for S
- **THEN** it ends each time with 0, its standard error is empty, and its output holds the notice

#### Scenario: The reminder beside the notice

- **WHEN** the server answers with 401, and the hook runs for S, once at a start that brings the notice and once at a start after a compaction, which brings none
- **THEN** `additionalContext` is the same text in both, and says that the works were not read

#### Scenario: The works were read

- **WHEN** the server gives three empty lists, in another case a work as `yours`, and the hook runs for S after a start at which it gave the notice
- **THEN** its output holds no `systemMessage`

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

### Requirement: What passes by itself is told to the session alone

The hook gives no notice when it asked the server and got no answer, got an answer with another status than those that the requirement "A person is told what keeps a session from the record until it is mended" names, or got an answer of another form, and none when the server could not read each place. The reminder says it, as the spec `telling-a-session-its-works` has it.

#### Scenario: A server that cannot be reached

- **WHEN** nothing listens at the address, in other cases the name of the server is not known, the server sends nothing for 10 seconds, closes the connection, and shows a certificate that the system does not trust, and the hook runs for S
- **THEN** its output holds each time no `systemMessage`, and `additionalContext` says that the works were not read

#### Scenario: A server that is not well

- **WHEN** the server answers with 403, 429, 500 and 503, with 200 and `<html>`, with 200 and `{}`, and with 1,000,001 bytes, each in a case of its own, and the hook runs for S
- **THEN** its output holds each time no `systemMessage`, and `additionalContext` says that the works were not read

#### Scenario: A place that was not read

- **WHEN** the answer gives three empty lists and `["Acme"]` as `notRead`, and the hook runs for S
- **THEN** its output holds no `systemMessage`, and `additionalContext` holds `Acme`

### Requirement: The notice comes at each start but one after a compaction

The hook gives the notice at each start for as long as the cause is there, also when an earlier start brought it. It gives none when `source` in its input is `compact`, because the session goes on and its last notice stands in the conversation above. An input without a `source`, and one with a word that no documentation names, count as another start.

#### Scenario: Each thing that brings a start

- **WHEN** the server answers with 401, and the hook runs for S with `startup`, `resume`, `clear`, `fork`, a word that no documentation names and `7` as `source`, without that field, and with a closed standard input, each in a case of its own
- **THEN** its output holds the notice each time

#### Scenario: A compaction

- **WHEN** no key is set, and in another case the server answers with 401, and the hook runs for S with `compact` as `source`
- **THEN** its output holds no `systemMessage`, and `additionalContext` says that the works were not read

#### Scenario: Three starts in a row

- **WHEN** no key is set, and the hook runs for S, for a second session that a person opened, and for S again
- **THEN** its output holds the notice each time

### Requirement: Only the person who opened the session gets the notice

The hook gives no notice for a session that no person opened, also when the record of a work names it, and none for one with `CLAUDE_CODE_REMOTE` as `true`. A session that a person reaches through a bridge gets it, and so does the session of a work that a person opened at a terminal.

#### Scenario: Sessions that nobody attends

- **WHEN** no key is set, and the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=0` for a process without the argument `--sdk-url`, in another case for such a session that the record of a work names, and in a third with `CLAUDE_CODE_REMOTE=true` and `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** its output holds each time no `systemMessage`, and in the second case `additionalContext` says that the works were not read

#### Scenario: Sessions that a person opened

- **WHEN** no key is set, and the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=0` for a process with the argument `--sdk-url`, and in another case with `CLAUDE_CODE_SESSION_ATTENDED=1` for a session that the record of a work names
- **THEN** its output holds the notice in both cases

### Requirement: `remind` turns the notice off, and `take` does not

While `remind` is `false` in the settings, the hook gives no notice. Settings that cannot be used bring the notice also when they hold `remind`, because `hivemind` takes no key from them. `take` changes nothing of the notice.

#### Scenario: The telling is off

- **WHEN** `remind` is `false`, and no key is set, and in another case the server answers each request with 401, and the hook runs for S
- **THEN** it ends with 0 without an output

#### Scenario: The telling is off in settings that cannot be used

- **WHEN** the settings hold `"remind": false` and a key that does not exist, and the hook runs for S
- **THEN** its output holds the notice, which names that key

#### Scenario: The taking is off

- **WHEN** `take` is `false`, in another case `true`, each while no key is set, and the hook runs for S
- **THEN** its output holds the notice in both cases

### Requirement: The notice holds no value of the settings, no key and no word of the server

Of the settings file the notice gives the path and the name of the key that is at fault, and no value, the address of the server among them. It does not hold the key by which the computer speaks to its server, also not one that stands by mistake as a value in the settings file or in a file of the key that cannot be used. It holds nothing that the server sent but the status.

#### Scenario: A key and an address

- **WHEN** the key is `k-3f9a`, the address is `https://work.example/s3cret-path`, and the server answers with 401 and `k-3f9a` in its body, in another case with 307 and an address with `k-3f9a` in it, and the hook runs for S
- **THEN** the notice holds neither `k-3f9a` nor `work.example` nor `s3cret-path`

#### Scenario: Words of the server

- **WHEN** the server answers with 401, in another case with 404, each with `WWW-Authenticate: Bearer realm="realm-9c2"`, `Retry-After: 4711` and the body `{"error":"ask-the-keeper"}`, and the hook runs for S
- **THEN** the notice holds neither `realm-9c2` nor `4711` nor `ask-the-keeper`

#### Scenario: Values in files that cannot be used

- **WHEN** the settings file is the text `"k-3f9a"`, in another case holds `"server":"https://ada:k-3f9a@work.example"`, and in a third the file of the key holds `k-3f9a k-77b2`, and the hook runs for S
- **THEN** the notice holds neither `k-3f9a` nor `k-77b2` nor `work.example`

### Requirement: The notice stands under the line on the companion

When the companion of the session did not begin either, `systemMessage` is two lines: the one that the spec `hook-of-claude-code` gives for that, and the notice under it.

#### Scenario: Both are there

- **WHEN** the companion takes 5 seconds until it holds its lock, no key is set, and the hook runs for S
- **THEN** `systemMessage` is two lines, of which the first says that this session takes no work, and the second is the notice

#### Scenario: A compaction leaves the line on the companion alone

- **WHEN** the companion takes 5 seconds until it holds its lock, no key is set, and the hook runs for S with `compact` as `source`
- **THEN** `systemMessage` is one line, which says that this session takes no work

### Requirement: The hook keeps nothing of a notice

The hook writes, changes and removes no file for the notice, and asks the server for the works once, as without it.

#### Scenario: What a notice leaves

- **WHEN** `take` is `false`, S has a companion, and the hook runs for S, once while the server answers with 401 and once while no key is set
- **THEN** the server gets one `GET /works` in the first case and no request in the second, and the folder that `HOME` names and the one for temporary files hold the files that they held, with their bytes
