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

Type a command after `rufin`, or after `flatpak run app.rufin.rufin` for the Flatpak. The
words after `play` and `search` are what to search for, without quotes:

```sh
rufin toggle
rufin volume +5
rufin play flashback
rufin play --album another secret
flatpak run app.rufin.rufin play --artist the cure
```

A command goes to the Rufin already running on this computer for your user, with a window or
headless; a Nightly's command reaches the Nightly. It needs no access token and works with the
web UI off. It exits with 0 once Rufin has done it, with 1 and the reason when it couldn't or
when Rufin isn't running, and with 2 when the command is wrong. `rufin --help` lists the
commands. Commands came in 0.22; an older Rufin opens `play` as a file named `play`.

| Command                                                             |                                                                                                                |
| ------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| `play`, `pause`, `toggle`, `stop`, `next`, `previous`               | `toggle` plays or pauses.                                                                                      |
| `play flashback`                                                    | Replaces the queue with the first track the search finds, and prints it.                                       |
| `play --album another secret`, `play --artist the cure`             | Plays the first album or artist instead.                                                                       |
| `play --lyrics some words`                                          | Plays the first track whose lyrics have the words.                                                             |
| `search flashback`                                                  | Lists the tracks, albums and artists found. `--lyrics` searches lyrics and prints the lines that matched.      |
| `seek 1:30`, `seek +10`, `seek -10`                                 | Goes to a position, or seconds forward or back.                                                                |
| `volume 40`, `volume +5`, `volume -5`                               | Sets the volume in percent, or raises or lowers it.                                                            |
| `mute on`, `shuffle off`, `auto-dj toggle`                          | Each takes `on`, `off` or `toggle`.                                                                            |
| `favorite on`, `favorite toggle`                                    | The same, for the current track.                                                                               |
| `repeat off`, `repeat one`, `repeat all`, `repeat cycle`            | `cycle` moves to the next mode.                                                                                |
| `sleep 30`, `sleep off`                                             | Sets the sleep timer in minutes, or turns it off.                                                              |
| `rate 3.5`, `rate 0`                                                | Rates the current track from 0.5 to 5 stars. `0` removes the rating.                                           |
| `queue`, `queue clear`                                              | Lists up to 100 rows around the current one, marked with `>`, or clears the queue.                             |
| `jump 3`                                                            | Plays that row of the queue, numbered as `queue` lists it.                                                     |
| `mix`                                                               | Plays a Mix with the options it was last made with.                                                            |
| `radio`                                                             | Starts radio from the current track.                                                                           |
| `equalizer`, `equalizer classical`, `equalizer on`, `equalizer off` | Prints whether the equalizer is on and lists its presets, or switches to a preset, which turns it on.          |
| `output`, `output default`                                          | Lists the audio outputs, or goes back to the default. `output` with a name from the list switches to that one. |
| `lyrics`                                                            | Prints the current track's lyrics.                                                                             |
| `status`                                                            | Prints the state, position, track, volume, shuffle, repeat and Auto DJ on one line.                            |
| `api GET /api`                                                      | Calls a route of the [HTTP API](#http-api).                                                                    |

Presets and outputs are named as the lists print them, in any case. `status`, `queue` and
`search` take `--json` for the API's answer. A file named like a command opens as `./NAME`.

Where the command is:

- **Linux packages:** `rufin`.
- **Flatpak:** `flatpak run app.rufin.rufin`, or `app.rufin.rufin.Nightly` for the Nightly.
- **macOS:** `/Applications/Rufin.app/Contents/MacOS/rufin`.
- **Windows:** `rufin`, in terminals opened after installing. Uninstalling takes it off your
  `PATH` again.

### Options

- **`--headless`:** runs without a window. It must come first. See
  [Web UI & headless](/docs/devices/web-ui).
- **`--listen [ADDRESS:PORT]`:** with `--headless`, serves the web UI and HTTP API (defaults
  to `127.0.0.1:1717`). Clients sign in with the profile's access token (created and printed on
  startup) or `RUFIN_API_TOKEN` if set.
- **`--gtk-decoration-layout LAYOUT`:** places the window buttons for this run, in GTK's
  format, such as `close,minimize,maximize:`; only used for development as a mockup for how controls look in different systems.

`rufin --help` lists `--headless` and `--listen` with the commands.

## HTTP API

The API is served with the [web UI](/docs/devices/web-ui), from the device running Rufin. Send
the access token from **Preferences → Controller** (or the token headless Rufin prints or reads
from `RUFIN_API_TOKEN`) as a Bearer token. `GET /api` lists every route with an example
payload.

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
