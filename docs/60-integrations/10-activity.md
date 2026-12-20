# Listening activity

## History

A play counts as a listen once you've heard half of the track, at most 4 minutes and at least
30 seconds for tracks over a minute. Tracks of 10 seconds or less need all of it, and a track
of unknown length counts after 4 minutes. Time you seek past doesn't count. Internet radio
isn't recorded. Skipping a track before it counts, with more than 5 seconds left, records a
skip.

On local folders, WebDAV and SMB, play counts are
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
and ListenBrainz. 

Your media servers see what you play from them. If a server also scrobbles to Last.fm or
ListenBrainz, connect that account in only one place, or each play counts twice.

Discord Rich Presence needs the Discord desktop app on the same computer.

## Now playing files

**Preferences → Integrations → Now playing files** keeps what plays in text files and a cover
image in a folder you pick, for streaming software such as OBS to show. The folder is on the
computer that runs Rufin, also when you set it from the [web UI](/docs/devices/web-ui), and the
settings stay on that device.

- The files are written again when the track changes. Pausing keeps them; stopping empties the
  text files and removes the cover.
- The cover is a PNG, at most 512 pixels on its shorter side, whatever its file name says. A
  track without a cover removes it.
- For a radio station, the files show the song it announces, with the station as the album.

## Private mode

Private mode stays on across restarts. It stops scrobbling, reports to your servers, Discord,
online lookups of artwork, tags and lyrics, radio station search and update checks. Plays
still go into your history, but are never sent later. Streaming, syncing favorites and
ratings, casting, [now playing files](#now-playing-files) and
[Rufin Connect](/docs/devices/connect) keep working.
[Offline](/docs/library/downloads#offline) instead stops all of it and sends plays later.
