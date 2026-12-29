<div align="center">

<img src="apps/web/public/favicon.svg" alt="" width="88">

# Last Media Server

**Your own films, shows and music, from your own server.**

Browse them in a web page or a Windows app.<br>
Play them in Halo, Last Music Player or any Subsonic app.

[Get started](#get-started) · [Connect your apps](#connect-your-apps) · [Outside your home](#outside-your-home) · [Security](#security) · [Development](#development)

<img src=".github/images/slides.webp" alt="Slides of the Windows app: the first screen, the film wall, a film, a show with its episodes, an album and the server page" width="900">

</div>

> [!WARNING]
> **Early alpha, security not tested.** Features, settings and the database can
> change without notice, and there is no published release or Docker image yet.
> Don't rely on it for your library, and be careful about opening it to the
> internet.

## What it does

- **Films, shows and videos.** Recognises your files, adds posters and details,
  and starts them in Halo. Clips it doesn't know go under Videos.
- **Music.** Search, covers, timed lyrics and streaming with seeking.
- **One look everywhere.** The web page and the Windows app have the same
  screens and functions.
- **An account for each person.** Invite people with a link and choose which
  libraries they see. The same account signs in to the web page, the Windows
  app, Halo and Last Music Player.
- **Other servers, in one place.** Link other servers as add-ons and choose
  their order.
- **Reachable from anywhere, if you want.** Use a built-in Cloudflare Tunnel or
  your own reverse proxy, with a page that guides you and checks the result.

It ships no media and nothing that fetches media: it serves your own files, plus
results from servers you choose to link. Details come from tags, local files and
a free public catalogue. A free TMDB key of your own is optional, and adds people
search and IMDb links in Halo.

Left out by design: playback in the browser, converting files, photos and books.

## Get started

Choose one of two ways. Both run the same server.

### With Docker

```sh
git clone https://github.com/xMags/last-media-server.git
cd last-media-server
MEDIA_DIR=/srv/media docker compose -f docker/compose.yml up -d --build
docker logs last-media-server   # shows the one-time setup code
```

Open `http://<your-server>:4810`, enter the setup code and add your folders.

`MEDIA_DIR` is the folder that holds your media. The server can read everything
in it but change nothing, so choose a folder with only media, not a whole drive.
If your media is in several places, [`docker/compose.yml`](docker/compose.yml)
shows how to add each folder.

### On Windows, without Docker

The Windows app can run the server by itself:

1. Build the app from source, as described in [apps/desktop](apps/desktop/README.md).
   There is no download yet.
2. Start it and choose **Run the server on this PC**.
3. Choose a name and password, then pick your media folders.

The server starts with Windows and stays in the system tray when you close the
window. Both can be turned off in the settings.

It runs in an app container, a closed box of Windows, and reads only the folders
you add in the app. So folders have to be on a disk of this PC that is formatted as
NTFS, and an add-on that runs on the same PC can't be reached. For either of
those, use Docker.

## Connect your apps

On the web page or in the Windows app, open **Server**, **People and apps**,
**Connect an app**. It shows the address for each app, and makes a key where one
is needed.

| App | What it plays | How it connects |
|---|---|---|
| [Halo](https://github.com/xMags/Halo) | Films, shows and videos | Your account, or a key |
| Last Music Player | Music | Your account, or a key |
| Subsonic and OpenSubsonic apps | Music | A Subsonic key, or your account in legacy password mode |

<details>
<summary><b>Halo</b></summary>

<br>

**With your account:** choose **Use your own server** in Halo, enter
`https://<your-server>/halo`, and sign in with your name and password. Your
add-ons, library, progress and settings stay on this server and sync between
your devices. This needs Halo 2.0.0 or newer, and an `https` address unless Halo
runs on the same PC.

**With a key:** under **Connect an app**, choose **Use a key instead of signing
in**, create a key, and paste the address it shows into Halo's add-ons. An
address on your home network works too. The key is part of the address, so treat
it like a password.

</details>

<details>
<summary><b>Last Music Player</b></summary>

<br>

The Player can find music anywhere and play it from this server when your library
has the song:

1. Create a key for Last Music under **Connect an app**.
2. In the Player, open **Addons** and choose **Add a playback addon**.
3. Enter the key and `http://<your-server>:4810/player` at home, or
   `https://<your-server>/player` from outside.

It also adds rows to the Player's Home, such as recently added music. Only your
own files are offered this way, not songs from linked servers. Nothing is
converted, so AIFF, APE, WavPack, `.alac` and `.oga` files are left out.

</details>

<details>
<summary><b>Subsonic and OpenSubsonic apps</b></summary>

<br>

In the music app, choose **Subsonic** or **Navidrome** and enter the server
address as shown in Last Media Server. Leave off `/rest` and `/music`.

- **Username and password**. Under **Connect an app**, choose **Subsonic**.
  Leave **This key also works in other apps** unchecked and choose **Create key**.
  Use the displayed username and paste the key into **Password**. This works
  with apps that send a salted token.
- **API key**. Enter a Subsonic key or an any-app key on its own.
- **Legacy password mode**. If your app offers this mode, use your regular
  account name and password over HTTPS. Some apps put the password in every
  request URL, which a proxy may log. A separate key is easier to revoke.

</details>

## Outside your home

Open **Server**, **Outside access** and choose one:

- **Cloudflare Tunnel** (recommended) works on any connection and needs no router
  changes. Create a tunnel in your Cloudflare account, paste its install command
  into the page, and add a route to the address the page shows. The server runs
  the tunnel itself.
- **Your own reverse proxy** suits a home with a public IP address. Point a domain
  at your home, forward ports 80 and 443, and use the Caddy or Nginx configuration
  the page fills in for you.

The page checks that the address really reaches this server before your apps get
it.

> [!IMPORTANT]
> Don't forward port 4810 itself. The server trusts what a proxy on your home
> network says about each visitor, so it should only be reachable through the
> proxy.

## Security

- **Your files:** media folders are only read, never changed. On Windows the app
  adds a permission to each folder you pick, so that the server may read it, and
  takes it away with the library.
- **Passwords and keys:** account passwords are hashed with Argon2id. The server
  looks up app keys and sessions by hash. It also keeps an encrypted copy of
  dedicated Subsonic keys to verify salted tokens. Your tunnel token and TMDB
  key are encrypted and never sent back to the browser.
- **Taking access back:** each key can be withdrawn on its own, which also ends its
  media links. Changing a password or removing a person ends their app sign-ins.
- **Signing in from apps:** Halo and Last Music Player support OpenID Connect
  with PKCE. Subsonic apps authenticate each request.
- **First start:** a new server can only be claimed with a code from its own log.

Found a security problem? See [SECURITY.md](SECURITY.md).

## Development

You need Node 24 and pnpm 10, and Rust for the Windows app.

```sh
pnpm install
pnpm dev                      # server on port 4810, with its data in dev-data/
pnpm --filter @lms/web dev    # web page on port 5173, reloads as you edit
pnpm test
pnpm typecheck
pnpm build
```

| Folder | What is in it |
|---|---|
| `apps/server` | The server: Node, Hono, Drizzle and SQLite |
| `apps/web` | The web page: React and Vite |
| `apps/desktop` | The Windows app: Rust and GPUI |
| `packages/protocol` | Types shared by the server and the web page |
| `docker` | Dockerfile and compose file |

Want to help? Start with [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

[AGPL-3.0-only](LICENSE). This product uses the TMDB API but is not endorsed or
certified by TMDB.
