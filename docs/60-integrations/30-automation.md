# Automation

Rufin takes commands from a terminal or your desktop's shortcuts, from scripts through the
HTTP API, and from automation apps on Android.

## Command line

### Opening files

```sh
rufin song.flac album.m3u https://example.com/stream.pls
```

Rufin replaces the queue with what you give it and starts the first item. M3U, PLS and XSPF
playlists are read, including playlists inside playlists, with paths relative to the
playlist. An M3U8 that is an HLS stream plays as a stream. If Rufin is already running, they
open in it. A `rufin://` link offers to join its [room](/docs/devices/rooms).

### Commands

```sh
rufin toggle
rufin volume +5
rufin shuffle on
rufin play --album kind of blue
```

A command goes to the Rufin already running on this computer for your user, with a window or
headless; a Nightly's `rufin` reaches the Nightly. It needs no access token and works with the web UI off. It exits with 0 once Rufin
has done it, with 1 and the reason when it couldn't or when Rufin isn't running, and with 2
when the command is wrong. `rufin --help` lists the commands.

| Command | |
| --- | --- |
| `play`, `pause`, `toggle`, `stop`, `next`, `previous` | |
| `play SEARCH` | Replaces the queue with the first track the search finds and prints which. `--album` and `--artist` play the first album or artist, `--lyrics` searches lyrics. |
| `seek 1:30`, `seek +10`, `seek -10` | A position, or seconds from here. |
| `volume 40`, `volume +5`, `volume -5` | Percent. |
| `mute`, `shuffle`, `auto-dj`, `favorite` | Each takes `on`, `off` or `toggle`. `favorite` is for the current track. |
| `repeat off`, `one`, `all`, `cycle` | |
| `sleep 30`, `sleep off` | The sleep timer, in minutes. |
| `rate 3.5` | Rates the current track from 0.5 to 5 stars. `rate 0` removes the rating. |
| `queue`, `queue clear` | `queue` lists up to 100 rows around the current one. |
| `jump 3` | Plays that row of the queue, numbered as `queue` lists it. |
| `mix` | Plays a Mix with the options it was last made with. |
| `radio` | Starts radio from the current track. |
| `equalizer`, `equalizer NAME`, `equalizer on`, `off` | Lists the presets, or switches to one by name. |
| `output`, `output NAME`, `output default` | Lists the audio outputs, or switches to one by name. |
| `lyrics` | Prints the current track's lyrics. |
| `search SEARCH` | Lists the tracks, albums and artists found. `--lyrics` searches lyrics. |
| `status` | Prints the state, position, track, volume, shuffle, repeat and Auto DJ on one line. |
| `api METHOD PATH [JSON]` | Calls a route of the [HTTP API](#http-api). |

`status`, `queue` and `search` take `--json`. A file named like a command opens as
`./NAME`.

Where the command is:

- **Linux packages:** `rufin`.
- **Flatpak:** `flatpak run app.rufin.rufin`.
- **macOS:** `/Applications/Rufin.app/Contents/MacOS/rufin`.
- **Windows:** `rufin`, in terminals opened after installing. Uninstalling takes it off your
  `PATH` again.

### Options

- **`--headless`:** runs without a window. It must come first. See
  [Web UI & headless](/docs/devices/web-ui).
- **`--listen [ADDRESS:PORT]`:** with `--headless`, serves the web UI and the API, on
  127.0.0.1:1717 when you leave out the address. It needs `RUFIN_API_TOKEN` set to the token
  clients must send.
- **`--gtk-decoration-layout LAYOUT`:** places the window buttons for this run, in GTK's
  format, such as `close,minimize,maximize:`; only used for development as a mockup for how controls look in different systems.

`rufin --headless --help` lists the headless options.

## HTTP API

The API is served with the [web UI](/docs/devices/web-ui), from the device running Rufin. Send
the access token from **Preferences → Controller**, or `RUFIN_API_TOKEN` when headless, as a
Bearer token. `GET /api` lists every route with an example payload.

```sh
curl -H "Authorization: Bearer $TOKEN" http://127.0.0.1:1717/api/playback
curl -X POST -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"position_ms": 30000}' http://127.0.0.1:1717/api/playback/seek
```

`GET /api/playback/events` follows playback as server-sent events, and `GET /api/events`
follows playback, library changes and lyrics together.

On the computer running Rufin, `rufin api` calls the same routes without a token or the web
UI:

```sh
rufin api GET /api
rufin api POST /api/playback/seek '{"position_ms": 30000}'
```

Repeated wrong tokens lock an address out for a while.

## Android

Turn on **Let other apps control Rufin** under **Settings → Advanced**. 

An automation app's app shortcut action then lists Rufin's playback commands, **Shuffle all**,
what you've Saved and Home's Quick Mix entries; use it to play something specific. To send a
command as an intent instead:

| Field | Value |
| --- | --- |
| Action | `app.rufin.rufin.action.COMMAND` |
| Data | `rufin-home://command/play` |
| Package | `app.rufin.rufin`, or `app.rufin.rufin.Nightly` for nightly builds |
| Class | `app.rufin.rufin.AutomationActivity`, as an activity |

In place of `play`, the data takes `pause`, `play-pause`, `next`, `previous`, `favorite`,
`shuffle`, `auto-dj` or `sleep-timer`. `favorite`, `shuffle` and `auto-dj` switch on and off,
and `favorite` is for the current track. `sleep-timer` works as its
[Quick Settings tile](/docs/integrations/home-screen#quick-settings-tiles) does. A command
starts Rufin when it isn't running.
