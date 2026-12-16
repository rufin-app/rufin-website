# Web UI & headless

The web UI lets you control Rufin from a browser, and play music in that browser too.

Turn it on under **Preferences → Controller**. It listens on port 1717 by default (or the next
free port) and only accepts local connections until you turn on **Allow remote connections**. A
browser stays signed in for a year; regenerating the **Access token** signs all browsers out.

The web UI uses Rufin's **Language**, or the browser's language when **Language** follows the
system.

Rufin serves plain HTTP. Put it behind an HTTPS reverse proxy to reach it from outside your
network.

## Playing in the browser

Pick **This browser** from the output list (under the cast button) to play audio in the
browser. You need to pick it once in that browser so it allows sound playback. While the tab
stays open, your other devices also list it as an output under its session name.

Everything under [Sound](/docs/playback/sound) works as on **This device**. Rufin sends FLAC to
the browser, or Opus or AAC if the browser doesn't support FLAC. Videos play with both picture
and sound.

Closing the tab or losing the connection stops playback, and it resumes when the tab
reconnects. [Bit-perfect playback](/docs/playback/bit-perfect) isn't available in a browser.

## Running headless

Run Rufin without a window on a server or headless machine:

```sh
rufin --headless --listen 0.0.0.0:1717
```

Headless Rufin uses the local desktop profile and its **Access token**. On startup it creates a
token if there isn't one and prints it. The first browser to open the web UI can sign in with
**Continue** without a token; later browsers use the token or Quick Connect. Other
**Controller** settings are ignored in headless mode.

Set `RUFIN_API_TOKEN` to use your own token instead; this also disables the tokenless first
sign-in. With Rufin Connect on, the headless instance appears as one of your devices. See
[Automation](/docs/integrations/automation) for CLI options and the HTTP API.

## Container

The image `ghcr.io/rufin-app/rufin` runs headless Rufin with the web UI on amd64 and arm64.
Available tags are `latest` (newest release), a pinned version like `0.22` or `0.22.1`, and
`unstable` (daily build from `master`).

```sh
docker run -d --name rufin --network host -e TZ=Europe/Berlin \
  -v rufin:/data -v /path/to/music:/music:ro \
  ghcr.io/rufin-app/rufin
```

Podman works with the same options (replace `docker` with `podman`).

Open `http://localhost:1717` in a browser. The first browser signs in with **Continue**. Later
browsers sign in with Quick Connect or the access token shown in `docker logs rufin` (stored in
`/data`).

- **`/data`:** stores settings, the library, caches, saved logins and the access token. You can
  mount a host folder instead of a named volume.
- **`/music`:** default music folder shown during setup. You can mount additional folders
  anywhere and pick them with **Browse...**. Mounting read-only (`:ro`) prevents editing tags
  or writing loudness tags to files.
- **`--network host`:** lets Rufin find Google Cast, UPnP and Rufin Connect devices on your
  network. Without it, publish port 1717 (`-p 1717:1717`) and add speakers under
  [Renderers by address](/docs/playback/output#renderers-by-address).
- **Port:** if port 1717 is already in use, add `--listen 0.0.0.0:PORT` after the image name.
- **`TZ`:** time zone used to group listening history by day (defaults to UTC).
- **`--user uid:gid`:** runs Rufin as a specific user instead of root inside the container.
  Under rootless Podman, container root already maps to your user; add `--userns keep-id` if
  you also pass `--user`.
- **`--device /dev/snd`:** gives Rufin access to the host's sound cards for local playback.
- **`--device /dev/dri`:** enables GPU hardware encoding for video playback in the browser. On
  SELinux hosts, allow it once with `sudo setsebool -P container_use_dri_devices 1`.
- **`RUFIN_API_TOKEN`:** sets a fixed access token instead of generating one.
- **`RUFIN_TRUSTED_PROXIES`:** comma-separated list of reverse proxy IP addresses or CIDR
  ranges so sign-in rate limits and the session list use the forwarded client IP.
- **SELinux (Fedora, RHEL, etc.):** add `:z` to host folder mounts (for example
  `/path/to/music:/music:ro,z`), or use `--security-opt label=disable` for drives shared with
  other services.

### As a systemd service (Podman)

With rootless Podman, you can also run Rufin as a systemd user service using a quadlet at
`~/.config/containers/systemd/rufin.container` (other init systems like dinit can be set up
similarly):

```ini
[Unit]
Description=Rufin
After=network-online.target
Wants=network-online.target

[Container]
Image=ghcr.io/rufin-app/rufin:latest
AutoUpdate=registry
ContainerName=rufin
Network=host
Environment=TZ=Europe/Berlin
Volume=rufin:/data
Volume=/path/to/music:/music:ro,z

[Service]
Restart=always

[Install]
WantedBy=default.target
```

Start it with `systemctl --user daemon-reload && systemctl --user start rufin`. View the access
token with `journalctl --user -u rufin`.
