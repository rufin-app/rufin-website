# Command line & API

## Opening files

```sh
rufin song.flac album.m3u https://example.com/stream.pls
```

Rufin replaces the queue with what you give it and starts the first item. M3U, PLS and XSPF
playlists are read, including playlists inside playlists, with paths relative to the
playlist. An M3U8 that is an HLS stream plays as a stream. On Linux, if Rufin is already
running, they open in that window. A `rufin://` link offers to join its
[room](/docs/devices/rooms).

## Options

- **`--headless`:** runs without a window. It must come first. See
  [Web UI & headless](/docs/devices/web-ui).
- **`--listen [ADDRESS:PORT]`:** with `--headless`, serves the web UI and the API, on
  127.0.0.1:1717 when you leave out the address. It needs `RUFIN_API_TOKEN` set to the token
  clients must send.
- **`--gtk-decoration-layout LAYOUT`:** places the window buttons for this run, in GTK's
  format, such as `close,minimize,maximize:`.

`rufin --headless --help` lists the headless options.

## Debug logging

Set `RUST_LOG=debug` to turn on debug logging from the start and see the log in the terminal:

```sh
flatpak run --env=RUST_LOG=debug app.rufin.rufin              # Flatpak
RUST_LOG=debug rufin                                          # other Linux packages
RUST_LOG=debug /Applications/Rufin.app/Contents/MacOS/rufin   # macOS
```

Any other value is read as a Rust log filter. On Windows, only `--headless` prints to the
terminal; otherwise use **Logs** or the log folder, see
[Troubleshooting](/docs/getting-started/troubleshooting).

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

Repeated wrong tokens lock an address out for a while. Rufin serves plain HTTP, so put it
behind a reverse proxy with HTTPS to reach it from outside your network.
