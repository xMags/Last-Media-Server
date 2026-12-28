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
again after changing the server or its web page. It downloads a fixed version of
`ffmpeg` and `ffprobe` the first time and checks it. It also takes along
`cloudflared` when that is installed on the PC, which a Cloudflare Tunnel needs.

`--profile NAME` keeps a separate sign-in and settings, for trying things
against another server. A server run with a profile answers only to this PC.

## Make the installer

This also needs the [.NET SDK](https://dotnet.microsoft.com/download).

```sh
pnpm installer:desktop
```

The setup program and the update files are then in
`apps/desktop/target/installer/releases`. Nothing is published.

For a new version, raise the number in `apps/desktop/Cargo.toml`,
`apps/server/package.json` and `apps/server/src/version.ts` first; the command
stops when they differ. Keep the files of earlier versions in the folder, because
the small updates are made from them.

An installed app looks for a new version in this repository's releases once a
day and downloads it. It installs the version when the person agrees, or the
next time it starts and nothing of it is running. Settings, accounts and
libraries are in a folder of their own, which updating and removing the app leave
alone. Before a new version opens the database, the old one is copied to the
folder `before-update` beside it.

The setup program isn't signed, so Windows warns about it before it is run.

To try updating without publishing, build with `LMS_UPDATE_SOURCE` set to a
folder with the update files, and with `LMS_INSTALLER_ID` set to another name so
that it installs beside the real app.

## Checks

From the root of the repository, `pnpm check:desktop` runs the formatter, the
linter and all tests.

## Layout

```
crates/api       Talks to the server
crates/library   Sorting, searching, wording and layout sums, without any UI
crates/host      Runs the server on this PC, with its icon beside the clock
crates/updates   Finds, downloads and installs new versions
crates/app       The window and its screens
```
