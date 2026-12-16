# Getting started

Rufin runs on Linux, Windows, macOS and Android. It plays most audio and video files, can pair a video with a track, and also has verifiable bit-perfect playback.

Rufin Connect can sync your devices on the same network without any kind of network setup or a connection. Rooms uses the same connection model, and with a relay, you can listen together with friends and chat with them. Under the hood; this is peer-to-peer, post-quantum, and end-to-end encrypted.  

On desktop, Rufin can be controlled through CLI; and on Android, automation by other apps can be enabled from Advanced settings. On both, it can also be controlled through its Web API, or through the Web UI.

## Install

The [download page](https://rufin.app/download) lists every package with its commands.

- **Linux:** the [Flatpak on Flathub](https://flathub.org/apps/app.rufin.rufin) works on any
  distribution. Rufin is also in a Fedora COPR (`screwyy/rufin`), the AUR (`rufin-bin`, or `rufin` and
  `rufin-git` that are built from source), nixpkgs (`rufin`) and the
  [karioverlay](https://git.fumo.pet/kariga/karioverlay) Gentoo overlay (`media-sound/rufin`).
- **Windows:** the installer on the
  [latest GitHub release](https://github.com/rufin-app/rufin/releases/latest). 
- **macOS:** `brew install --cask screwys/tap/rufin`, or the `.dmg` on the latest release.
- **Android:** 7.0 or newer, from [F-Droid](https://f-droid.org/packages/app.rufin.rufin/), or
  from [Obtainium](https://obtainium.imranr.dev/) with `https://github.com/rufin-app/rufin`.
- **Container:** `ghcr.io/rufin-app/rufin` (Docker or Podman, amd64 and arm64), headless Rufin
  with the web UI. See [Container](/docs/devices/web-ui#container).

To build Rufin yourself, see [Build from source](/docs/getting-started/build).

Rufin isn't notarized by Apple, so you need to clear the quarantine flag once
after installing:

```bash
xattr -dr com.apple.quarantine /Applications/Rufin.app
```

### Updates

On Windows and with Homebrew (ARM MacOS), **Automatic updates** under **Preferences → General** installs updates when Rufin starts. On Intel Macs, you need to update the`.dmg` by hand.


