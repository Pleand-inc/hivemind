## MODIFIED Requirements

### Requirement: The computer tells a leaving with `PATCH /sessions/<session>` and the state `left`

`<session>` is the session that the person left, or one that was cleared before it in the same window and whose works did not pass on. Each is told with a request of its own. The body is `{"state":"left"}`. The request has the headers of a `PATCH`, and holds beside the session and the key nothing of the computer or of the session: no reason, no folder, no process and no name of a work.

#### Scenario: A person leaves

- **WHEN** a person leaves S, which runs in the folder `/Users/ada/engine` and holds `move-the-button`
- **THEN** the server gets one `PATCH` at `/hivemind/sessions/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` with the body `{"state":"left"}` and the headers `Authorization: Bearer k-3f9a` and `Content-Type: application/merge-patch+json`, and `k-3f9a` in no other part of it, and `/Users/ada`, `move-the-button`, `prompt_input_exit`, the name of the computer, the number of the process of the session and the name of the person's account in none

#### Scenario: A person leaves after a `/clear` that passed nothing on

- **WHEN** S is cleared, R begins after it while the server answers the following with 500, and the person leaves R
- **THEN** the server gets a `PATCH` at `/hivemind/sessions/1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15` and then one at `/hivemind/sessions/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, and the two are the same in everything but the session in the path
