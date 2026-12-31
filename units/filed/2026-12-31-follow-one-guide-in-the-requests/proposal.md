# Follow one guide in the requests

## Why

`hivemind` writes the record of works, tells how a session is and tells a question with requests whose paths end in a word for the act, such as `POST /works/<name>/start` and `POST /sessions/<session>/leave`. Each new act brought a path of its own, and whoever writes a server has to learn each of them.

The [Microsoft Azure REST API Guidelines](https://github.com/microsoft/api-guidelines/blob/vNext/azure/Guidelines.md) answer the questions that such a path leaves open: which thing a request changes, which method says what becomes of it, whether it can come twice, and how a refusal looks. A server gets addresses that follow this guide. `hivemind` has to send its requests there, so that the earlier addresses can end.

## What Changes

- **The record is written at the work itself.** `start` and `open` put the work, `request`, `note` and `complete` change it, `tick` and `untick` change one part of it, and `claim` and `release` put the session among its holders and take it out.
- **A session has one address.** That its person left it, that it follows earlier ones after `/clear`, and how it is are changes of `/sessions/<session>`.
- **A question is put under its identifier**, and its end is a change of it.
- **The session and the organization stand in the path or in the query**, and in no body.
- **A refusal is the status 400, 404 or 409 with a code and a message.** `hivemind` goes by the code as it went by the word before, and prints the same lines for it.
- **`release` prints one line and no entry**, because its answer has no work:

  ```
  This session does not hold the work move-the-button.
  ```

  With `--organization` or `--without-organization` the line names that place too. The command ends with 0 also when the session did not hold the work, where it was refused before.
- **A `note` with a branch and a text, and a `release` with `--next`, are two requests.** When the first was done and the second was not, the command says what it wrote and that it can be run again.

Taking a work, the steps, the heartbeats, the reading of the works and the asking for an answer stay as they are, and so do the words of each command.

## What it costs

- A program of this version writes nothing into the record of a server that does not have the new addresses. The server has to have them before the program goes to a computer.
- `hivemind work release` no longer shows the work as it was left, and does not say whether somebody else holds it.
- A `note` or a `release` can be done in part. Before, one request did all of it or nothing.
- A `release --next` whose second answer was lost can have given the work back. The same command then ends with 1 and says that no session holds the work, as it did before this change.
- The id of the session and the name of the organization stand in the address of a request. A server or a proxy that keeps a list of the addresses keeps them too.

## Not in this change

- the requests at `/holds`, `/works/<identifier>/steps` and `/works/<identifier>/heartbeats`
- the end of the earlier addresses, which a server decides
- a release

## Capabilities

### Modified Capabilities

- `requests-to-the-server`: the method, the path, the query, the body and the answers of the requests on the record, on a session and on a question, and what a server does with them.
- `holding-work`: what `release` prints, what a command says that was done in part, and where the word of a refusal stands.
- `questions-of-a-session`: the bodies of a question and of its end.
- `leaving-a-session`, `following-a-cleared-session`: the request that each of them sends.
- `telling-whether-a-session-works`: the request, and the word for a state that the computer does not know.
- `telling-a-session-its-works`: that the hook writes nothing is seen by each method and not by `POST` alone.
- `telling-a-terminal-the-work`: a command of two requests tells the terminal once, or nothing.

## Impact

- `crates/hivemind`: the module of the requests, that of the record of works, that of the commands on it, and the server of the tests.
- `README.md`: what a command prints that ends with 0, and what one says that ends with 1.
- A server: it needs the new addresses, as the spec `requests-to-the-server` gives them.
