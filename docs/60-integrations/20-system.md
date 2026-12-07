# System

## Media controls and tray

Rufin takes media keys and the system's media controls on every platform. On Linux, they can
also change the volume and show the current lyrics. While music plays, Rufin keeps the system
awake.

**Keep Rufin running after closing the window** also turns on the tray icon. On Linux, the
tray needs a desktop that shows StatusNotifierItem icons. On macOS, closing the window keeps
Rufin running; quit with ⌘Q.

On Android, **Keep running in the background**, under **Settings → General**, keeps
[Rufin Connect](/docs/devices/connect) reachable while Rufin is closed. Without
**Disable battery optimization**, Android may stop it.

## Saved passwords

Server passwords, tokens and scrobbling keys go in the system keyring: the Secret Service
(GNOME Keyring, KWallet) on Linux, Credential Manager on Windows, the Keychain on macOS and the
Android Keystore.

**Preferences → Advanced → Secret storage** can switch to **Legacy**, a `secrets.json` file
in Rufin's config folder that only your user can read and that isn't encrypted. Switching
signs you out of everything.

## Opening files

On Linux, Rufin opens audio files, M3U, PLS and XSPF playlists and `rufin://` links, so it
can be your default player. On Windows and macOS it opens `rufin://` links, which are
[room](/docs/devices/rooms) invites. To open files from a terminal, see
[Command line & API](/docs/integrations/command-line).

## Android Auto

Music picked in the car plays on the phone and replaces the queue. The car shows your
sidebar's pages in the same order, with the rest under **More** when it has less room. A page
lists up to 500 rows; search for the rest. Search finds songs, albums and artists, and the
Assistant plays the first match. The car's queue shows the current song and the next 49, and
can't be edited. Rooms, Rufin Connect and casting stay on the phone.
