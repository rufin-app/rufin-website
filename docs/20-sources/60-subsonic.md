# Subsonic & Navidrome

Rufin works with Navidrome and any server that speaks the OpenSubsonic or Subsonic API.
Favorites, playlists and play counts are saved on the server. Ratings are whole stars there.
With **Enable partial star ratings** on, Rufin keeps your half star and sends the next whole
star up. Ratings changed in other apps can take up to a day to show in Rufin.

These servers can't take tag edits, so tag and lyrics edits are written to the files through
[Local File Access](/docs/sources#local-file-access). Lyrics are synced where the server
supports the OpenSubsonic lyrics extension.

Internet radio stations on the server show on the [Radio](/docs/playback/radio) page. Track,
album, artist and playlist radios take the server's similar songs for their share of
[**Server recommendations**](/docs/playback/queue#auto-dj-and-radios). A server with sonic
analysis, such as Navidrome with the AudioMuse-AI plugin, picks by how songs sound for Auto DJ
and radios from a track.

## When changes show up

Rufin rereads the library when the server reports a finished scan, and in full once a day.
Rufin never starts a scan itself, so new files appear after the server's own scan. A server
that reports only its track count, such as Nextcloud Music, shows added and removed tracks
that way; changed tags wait for the daily read or **Resync Library**.

## Navidrome

Added as **Navidrome**, a server shows changes as they happen and gives Rufin MusicBrainz IDs, every credited artist,
release types, moods, groupings, album versions and ReplayGain values, and playlist pictures
can be changed. Added as **OpenSubsonic**, it works without these.

Navidrome smart playlists are imported as regular playlists route, though Rufin offers editing their rules client-side.
