# requests-to-the-server

## ADDED Requirements

### Requirement: The status of an answer to the hook says what a person can mend

When the server answers the `GET /works` of the hook with 401, the computer reads that the server does not take the key with which the request came. After 404 and after each status from 300 to 399 it reads that no record of works stands at the address to which the request went. The person has to mend either one on the computer, and is told so as the spec `telling-a-person-what-to-mend` says. After any other answer that gives no list, and after none, the computer reads neither of the two, and the person is told nothing. An answer that is not whole within the 5 seconds counts as none, and one above 1,000,000 bytes as another one, whatever their status is. Else the computer goes by the status alone, and reads neither the body nor the headers for it.

#### Scenario: Each status

- **WHEN** the server answers the `GET /works` of the hook for S with 401, with 404, with 300, 304 and 399, with 301, 302, 303, 307 and 308 and an address, and with 400, 403, 408, 429, 500 and 503, each in a case of its own and each with the body `{"error":"unknown key"}` where the status can have one
- **THEN** the person is told that the server does not take the key after 401, that no record of works stands at the address after 404 and after each of the eight from 300 to 399, and nothing after the other six

#### Scenario: A header that speaks of the key

- **WHEN** the server answers the hook for S with 403 and `WWW-Authenticate: Bearer error="invalid_token"`, and in another case with 404 and the same header
- **THEN** the person is told nothing in the first case, and in the second that no record of works stands at the address

#### Scenario: An answer that is not there

- **WHEN** the server closes the connection of the hook for S, in other cases answers with 200 and `{}`, with 401 and one byte of the body in each second, and with 401 and 1,000,001 bytes
- **THEN** the person is told nothing in any of them
