# Listening activity

In the web UI, these settings belong to the device running Rufin.

## History

A play counts as a listen once you've heard half of the track, at most 4 minutes and at least
30 seconds for tracks over a minute. Tracks of 10 seconds or less need all of it, and a track
of unknown length counts after 4 minutes. Time you seek past doesn't count. Internet radio
isn't recorded. Skipping a track before it counts, with more than 5 seconds left, records a
skip.

**History** keeps your last 100 listens. On local folders, WebDAV and Samba, play counts are
Rufin's own; servers show their own count. The listening overview opens by itself around the
end of each month and year; change that under **Preferences → Advanced → Listening overview**.

**Preferences → Library → Export Activity** saves listens and skips as Last.fm CSV,
ListenBrainz CSV, or Rufin's JSONL. **Import Activity** reads a ListenBrainz export (ZIP or
JSONL), Rufin's JSONL, a CSV of listens, or a CSV of play counts with a `plays` or `playcount`
column. Rufin matches lines by file path, or by artist and title, and skips lines that match
nothing. Imported play counts replace the track's count, and imported listens aren't
scrobbled.

## Scrobbling and Discord

Songs of 30 seconds or less never scrobble, and radio songs scrobble only when the station
sends an artist. Self-hosted servers such as Koito or Maloja work alongside Last.fm, Libre.fm
and ListenBrainz. If Libre.fm's sign-in page doesn't load, Libre.fm is blocking your IP range
or VPN.

Your media servers see what you play from them. If a server also scrobbles to Last.fm or
ListenBrainz, connect that account in only one place, or each play counts twice.

Discord Rich Presence needs the Discord desktop app on the same computer, and isn't on
Android.

## Private mode

Private mode stays on across restarts. It stops scrobbling, reports to your servers, Discord,
online lookups of artwork, tags and lyrics, radio station search and update checks. Plays
still go into your history, but are never sent later. Streaming, syncing favorites and
ratings, casting and [Rufin Connect](/docs/devices/connect) keep working.
