# Last Media Server for Windows

A native desktop app for browsing the library of a Last Media Server. It needs
a server of version 0.2.0 or later and Windows 10 or 11.

Not finished yet: films, shows and albums can't be started in a player from
here, and the server is still managed from its web console.

## Build and run

Install [Rust](https://rustup.rs) and the C++ build tools of Visual Studio.
The right Rust version is fetched on the first build.

```sh
cd apps/desktop
cargo run --release
```

`--profile NAME` keeps a separate sign-in and settings, for trying things
against another server.

## Checks

From the root of the repository, `pnpm check:desktop` runs the formatter, the
linter and all tests.

## Layout

```
crates/api       Talks to the server
crates/library   Sorting, searching, wording and layout sums, without any UI
crates/app       The window and its screens
```
