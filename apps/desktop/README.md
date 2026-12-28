# Last Media Server for Windows

A native desktop app to browse and manage a Last Media Server, for Windows 10
and 11. It runs the server itself, or connects to one of version 0.2.0 or
later that runs elsewhere, for example in Docker.

## Build and run

Install [Rust](https://rustup.rs) and the C++ build tools of Visual Studio.
The right Rust version is fetched on the first build.

```sh
pnpm install
pnpm bundle:desktop   # puts the server beside the app, so that the app can run it
cd apps/desktop
cargo run --release
```

Without the second step the app can only connect to a server elsewhere. Run it
again after changing the server or its web page. It also takes along `ffprobe`,
`ffmpeg` and `cloudflared` when they are installed on the PC; a Cloudflare
Tunnel needs the last one.

`--profile NAME` keeps a separate sign-in and settings, for trying things
against another server. A server run with a profile answers only to this PC.

## Checks

From the root of the repository, `pnpm check:desktop` runs the formatter, the
linter and all tests.

## Layout

```
crates/api       Talks to the server
crates/library   Sorting, searching, wording and layout sums, without any UI
crates/host      Runs the server on this PC, with its icon beside the clock
crates/app       The window and its screens
```
