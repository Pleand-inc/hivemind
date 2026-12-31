# requests-to-the-server

## ADDED Requirements

### Requirement: An `append` is a `GET /works` and then the requests of a `claim`, a `request` and a `release`

A session can have the computer append parts to a work. That is no command of its own at the server. The computer sends these requests, each after the answer to the one before:

| Request | When it is sent |
| --- | --- |
| `GET /works` of the session | First |
| The `PUT` of a `claim` without `said` | After a list that tells whether the session holds the work, as the spec `holding-work` says, also when it does. The answer gives the parts of the work whole, which an entry of a list does not have to |
| The `PATCH` of a `request` with `parts` alone | After a claim that did what it asks, when there is a part to write. `parts` holds the text of each part in the answer to the claim, in their order and as it stands there, and the new ones behind them |
| The `DELETE` of a `release` | Only when the list did not give the work as one of `yours`. After the answer to the `PATCH`, whatever that answer is and also without one, and after the claim when there is no part to write |

The rules on a request of a command hold for each of them, and each has 10 seconds of its own.

#### Scenario: A work that nobody holds

- **WHEN** S appends `Oil it` to `move-the-button`, the list gives that work as `free`, and the answer to the claim has the parts `Left`, which is not done, and `Right`, which is done
- **THEN** the server gets a `GET` at `/hivemind/works?session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, a `PUT` at `/hivemind/works/move-the-button/holders/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` with the body `{}`, a `PATCH` at `/hivemind/works/move-the-button?session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` with the body `{"parts":["Left","Right","Oil it"]}`, and a `DELETE` at the path of the `PUT` without a body, in this order and nothing else

#### Scenario: A work that the session holds

- **WHEN** the list gives the work as one of `yours`, and S appends `Oil it`
- **THEN** the server gets the `GET`, the `PUT` and the `PATCH`, and no `DELETE`

#### Scenario: No part to write

- **WHEN** S appends `Left` to a work that has the part `Left`, once while nobody holds it and once while S holds it
- **THEN** the server gets the `GET`, the `PUT` and the `DELETE`, and in the other case the `GET` and the `PUT`

#### Scenario: Texts of every kind

- **WHEN** the answer to the claim has a part that is a text with a space at its begin and at its end, `"`, `\`, two line feeds, a tab, `é` and an emoji, and S appends another such text
- **THEN** the body of the `PATCH` is JSON, and `parts` holds exactly these two texts

#### Scenario: A text that the list shortens

- **WHEN** the list gives the work with the part `Le…`, once as `free` and once as one of `yours`, and the answer to the claim has the part `Left`
- **THEN** the `PATCH` has `Left` and not `Le…`

#### Scenario: A list or a claim that did not do what it asks

- **WHEN** the server answers the `GET` with 500, in another case closes the connection there, and in further cases gives a list without the work and refuses the `PUT` with `held`, answers it with 500, or closes the connection there
- **THEN** the server gets the `GET` alone in the first two cases, and in the others the `GET` and the `PUT` alone

#### Scenario: A list that does not tell whether the session holds the work

- **WHEN** the list has `["Acme"]` as `notRead` and gives no work, and S appends without a word on an organization
- **THEN** the server gets the `GET` alone

#### Scenario: Silence at each request

- **WHEN** the server sends nothing after the `GET`, in another case after the `PUT`, and in a third after the `PATCH` and after the `DELETE`
- **THEN** the computer gives up each of these 10 seconds after it was sent, the server gets the `GET` alone, in the other cases the `GET` and the `PUT` alone and the four requests, each once

#### Scenario: The key and another address

- **WHEN** S appends `Oil it` to a work that nobody holds, and in another case the server answers the `PUT` with 307 and the address of another server as `Location`
- **THEN** each request has the header `Authorization` with `Bearer`, a space and the key, and in the other case the server gets the `GET` and the `PUT` alone, and the other server nothing

#### Scenario: Parts that were not written

- **WHEN** nobody held the work, and the server refuses the `PATCH` with `bad-request`, in further cases answers it with 500, closes the connection there or sends nothing for 10 seconds
- **THEN** the server gets the `DELETE` after it each time, and each request once

#### Scenario: An organization

- **WHEN** S appends to a work that nobody holds, for the organization `Lifts & Sons`, for no organization, and without a word on it
- **THEN** the query of the `PUT`, the `PATCH` and the `DELETE` has `organization=Lifts%20%26%20Sons`, `organization=`, and no word on an organization, and that of the `GET` has none in any case

#### Scenario: A work that the session holds in an organization

- **WHEN** S appends without a word on an organization, and the list gives the work as one of `yours` with `"organization":"Lifts & Sons"`, in another case with `null` there
- **THEN** the query of the `PUT` and of the `PATCH` has `organization=Lifts%20%26%20Sons`, and in the other case `organization=`
