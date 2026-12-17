# Rufin Connect

Rufin Connect pairs your own devices into one profile, with no account or server. On
Android, it's under **Actions**. When a device joins, its own library data is
replaced by the profile, after Rufin asks. **Disconnect this device** leaves the profile and
keeps this device's library.

## What stays in sync

- **Synced:** sources with their logins, playlists with smart playlists, folders and
  pictures, favorites and ratings, listening history, lyrics you picked,
  [videos you paired](/docs/library/videos), scrobbling accounts, sidebar pins, and loudness,
  waveform and fingerprint analysis.
- **Synced library preferences:** **Prefer distinct track covers**, **Enable partial star ratings**, **Use sort tags**, **Group
  albums by folder**, **Split featured artists** and **External metadata lookup**.
- **Kept per device:** the queue, downloads, local folders, **Write ratings to files**, the
  device name, the sync folder and every other preference.

Two devices that are never on together still sync through a third device, or through a
[sync folder](#sync-folder).

## Playback and music between devices

The **Controller** menu on desktop, the **Rufin Connect** menu in the
[web UI](/docs/devices/web-ui) and the Rufin Connect card under **Actions** on Android list the
other devices with what each is playing or last played. **Continue here** brings a device's
queue to this one and pauses it there, and the round button beside it plays or pauses that
device.

When another device stops, Rufin offers **Continue from** that device, once for each stop. It
offers nothing while this device plays, casts or is in a [room](/docs/devices/rooms). Which
device it follows, or turning the offer off, is under **Preferences → Playback → Queue → When
Rufin starts**, described in [Queue history](/docs/playback/queue#queue-history), where what
each device last played is listed too.

Each device's local folders show on the others as a read-only source named after that
device, while it's online and running Rufin. It plays at this device's audio quality,
transcoded by the device that has the files, and
downloads from it are Opus at 128 kbps unless you change that source's download quality.
It doesn't play through the public relays, only on a direct connection or through your own
relay.

## Sync folder

A sync folder carries changes between devices that are rarely online together. It's set per
device, and can be a local folder another program keeps in step, or a folder on a WebDAV or
SMB connection. Rufin keeps its encrypted files in a `Rufin Connect` folder inside it. Don't
delete them: a device that hadn't read a deleted file misses that change.

## Connections and privacy

Devices on different networks meet through the relay set under **Preferences → Integrations
→ Iroh relay**: the Iroh project's public relays, or your own, with `?token=…` added for one
locked with a token. The relay setting syncs to every device, and
[rooms](/docs/devices/rooms) use it too. A relay sees which devices connect and from where,
never what they send.

Each device keeps logins in its system keyring, which Rufin Connect requires.
