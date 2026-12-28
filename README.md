# hivemind

A program on a person's computer that takes the work handed over on a web and starts an agent session for it. The computer asks a server outward and takes no connection from outside. A person registers the computer once, and the server is one whose address the person sets.

Nothing of it is built yet. It is to be written in Rust, with proofs by `cargo-anneal` and models in Quint.

The specs are in `specs/`, one folder a part, and a change to them is a unit in `units/`, kept with `spec-units`.

## Checks

```sh
git submodule update --init
pnpm install
pnpm run specs:check
pnpm run comments:check
```

## Licence

Apache-2.0, in `LICENSE`.
