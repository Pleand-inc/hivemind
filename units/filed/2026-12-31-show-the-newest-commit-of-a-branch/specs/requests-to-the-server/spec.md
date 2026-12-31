# requests-to-the-server

## ADDED Requirements

### Requirement: The computer reads a branch with `GET /repositories/<owner>/<repository>/branches/<branch>`

The request has no query. In the name of the branch each byte of its UTF-8 is percent-encoded that is no letter of ASCII, no digit and none of `-`, `.`, `_` and `~`. The names of the owner and of the repository hold nothing to encode.

#### Scenario: A branch

- **WHEN** `hivemind branch show ada/engine develop` runs, and in another case `hivemind branch show Ada-1/engine_2.js 'release/1 ü%?#'`
- **THEN** the server gets one `GET` at `/hivemind/repositories/ada/engine/branches/develop`, and in the other case at `/hivemind/repositories/Ada-1/engine_2.js/branches/release%2F1%20%C3%BC%25%3F%23`, each with the header `Authorization: Bearer k-3f9a`, without a query, without a body and without the header `Content-Type`, and `k-3f9a` stands in no other part of it

### Requirement: The rules on a request hold for the `GET` of a branch

What this spec says of the proxy of the environment, of a redirect, of the certificate and of the 10 seconds holds for the `GET` of a branch. Its answer has arrived when it is whole. The computer sends the request once.

#### Scenario: A redirect and a proxy

- **WHEN** the server answers the request with 302 and the address of a second server, and in another case `ALL_PROXY` names that second server
- **THEN** the second server gets no request in either case, and the command ends with 1 in the first and prints the commit in the second

#### Scenario: A certificate that the system does not trust

- **WHEN** the server shows a certificate that the test made and that the system does not trust
- **THEN** the server gets no request, and the command ends with 1

#### Scenario: A body that does not end

- **WHEN** the server answers with 200 and its headers and then sends one byte of the body in each second
- **THEN** the command ends with 1 between 9.9 and 12 seconds after it began, and the server got one request

### Requirement: The answer to the `GET` of a branch gives its newest commit

The answer has the status 200 and an object in JSON with `commit`, 40 or 64 hexadecimal digits in lower case. The computer passes over each other key. The status 404 says that the server knows no commit of the branch. An answer with another status, one of more than 1,000,000 bytes, one that is no JSON, and one whose `commit` is missing or has another form gives no commit.

#### Scenario: An answer with more than the commit

- **WHEN** the server answers with 200 and an object that holds a commit of 40 digits and `mergedAt`, and in another case one of 64 digits alone
- **THEN** the computer reads the commit in both cases

#### Scenario: Answers that give no commit

- **WHEN** the server answers with 200 and `{}`, with a `commit` that is `null`, that has 39 digits, 41, 63 and 65, that is 40 letters `g`, that has 40 digits in upper case and that is `--upload-pack=x`, with a list, with a text that is no JSON and with a commit in an object of 1,000,001 bytes, and with 201, 404 and 500 and a commit that fits
- **THEN** the computer reads no commit in any case
