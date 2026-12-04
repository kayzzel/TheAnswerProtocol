# TheAnswerProtocol

A shared-world retro text adventure (TAP): a multiplayer MUD-style game with
a TCP server speaking a line-based protocol, a CLI client and a GUI client.
Written in Rust.

## Building and Running

The project is a [Cargo workspace](https://doc.rust-lang.org/cargo/reference/workspaces.html):
`cargo` is the build system, and a `Makefile` at the repository root orchestrates
the common workflows. The workspace holds four crates:

| Crate          | Purpose                                             |
|----------------|-----------------------------------------------------|
| `tap-protocol` | Shared protocol types between server and clients    |
| `tap-server`   | The game server binary                              |
| `tap-client`   | The CLI client binary                               |
| `tap-gui`      | The GUI client binary                               |

Prerequisites: a Rust toolchain with the `rustfmt` and `clippy` components
(`rustup component add rustfmt clippy`).

```sh
make install        # fetch dependencies and compile (debug)
make run-server     # run the server (HOST=... PORT=... WORLD=... to overwrite)
make run-client     # run the CLI client (address chosen inside the client)
make run-client-gui # run the GUI client
make lint           # rustfmt check + clippy with warnings denied
make clean          # remove build artifacts
```

Run `make help` for the full list of rules. The server listens on
`127.0.0.1:4242` by default and loads world data from `world/world.yaml`.
