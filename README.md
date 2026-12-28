# hivemind

A program on a person's computer that takes the work handed over on a web and starts an agent session for it. The computer asks a server outward and takes no connection from outside. A person registers the computer once, and the server is one whose address the person sets.

It takes no work yet. What is built is `hivemind key set`, which keeps the key by which the computer speaks to its server, `hivemind work show`, which prints what a work asks, the reading of the settings, and the two requests to the server and the start of an agent, which no command uses yet. It is written in Rust, and is to get proofs by `cargo-anneal` and models in Quint.

The specs are in `specs/`, one folder a part, and a change to them is a unit in `units/`, kept with `spec-units`.

## Checks

```sh
git submodule update --init
pnpm install
pnpm run test
pnpm run lint:rust
pnpm run format:check
pnpm run specs:check
pnpm run comments:check
```

## Licence

Apache-2.0, in `LICENSE`.
