# Getting started

Rufin runs on Linux, Windows, macOS and Android. A headless Rufin, for example on a home
server, is used from any browser through its [web UI](/docs/devices/web-ui). Settings paths in these docs start at **Preferences**;
on Android, that's **Settings**, at the bottom of the sidebar.

## Install

The [download page](https://rufin.app/download) lists every package with its commands.

- **Linux:** the [Flatpak on Flathub](https://flathub.org/apps/app.rufin.rufin) works on any
  distribution. Rufin is also in a Fedora COPR (`screwyy/rufin`), the AUR (`rufin-bin`, or `rufin` and
  `rufin-git` that are built from source), nixpkgs (`rufin`) and the
  [karioverlay](https://git.fumo.pet/kariga/karioverlay) Gentoo overlay (`media-sound/rufin`).
- **Windows:** the installer on the
  [latest GitHub release](https://github.com/rufin-app/rufin/releases/latest). It installs for
  your user only, without administrator rights.
- **macOS:** `brew install --cask screwys/tap/rufin`, or the `.dmg` on the latest release.
- **Android:** 7.0 or newer, from [F-Droid](https://f-droid.org/packages/app.rufin.rufin/), or
  from [Obtainium](https://obtainium.imranr.dev/) with `https://github.com/rufin-app/rufin`.

To build Rufin yourself, see [Build from source](/docs/getting-started/build).

Rufin isn't notarized by Apple, so you need to clear the quarantine flag once
after installing:

```bash
xattr -dr com.apple.quarantine /Applications/Rufin.app
```

### Updates

On Windows and with Homebrew (ARM MacOS), **Automatic updates** under **Preferences → General** installs updates when Rufin starts. On Intel Macs, you need to update the`.dmg` by hand.


