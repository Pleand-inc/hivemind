# Tell a server without a record apart

## Why

The hook asks the server at each start of a session which works the session holds. When the server answers with 404, the person reads a line that names two causes: the address in the settings is wrong, or the server keeps no record of works. The person has to find out which of the two it is, and each has another remedy.

The contract also does not say when a server answers with 401. A server can give it at one address and 403 or 404 at another, and the computer then takes a key that is not known for something else.

## What Changes

- **A server that keeps no record of works says so.** It answers the request for the works with 404 and a code of its own, `no-record`.
- **The line for the person names one cause.** After that code it says that the server keeps no record and how to turn the reminding off. After every other 404, and after a redirect, it says that the address is to be corrected. An answer that is too large or does not come whole in its time tells the person nothing, as before.
- **The contract promises 401.** A server answers every request whose key it does not know with 401, at each address of the contract, and nothing else with it.

## What it costs

- A server that keeps no record and does not give the code yet is told to the person as a wrong address, until it gives the code.

## Not in this change

- what the computer does after a 401 to each request. It stays as it is.
- a server that knows no leavings, no followings or no signs of a session. Each has its own answer already.

## Capabilities

### Modified Capabilities

- `requests-to-the-server`: the status for an unknown key, and the answer of a server without a record.
- `telling-a-person-what-to-mend`: the cause and the remedy after a 404.

## Impact

- `crates/hivemind`: the reading of the list of works, and the notice.
- A server that keeps a record: nothing, when it gives 401 for a key that it does not know.
