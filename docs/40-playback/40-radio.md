# Internet radio

For radios made from your library, see [Auto DJ and radios](/docs/playback/queue#auto-dj-and-radios).

## Stations

`.pls` and `.m3u` playlists play their first stream, and HLS streams play too. Station search
uses [radio-browser.info](https://www.radio-browser.info), except in
[private mode](/docs/integrations/activity#private-mode). **Suggested** comes from a list
built into Rufin, which takes new stations as pull requests to
[`radio-stations`](https://github.com/rufin-app/rufin/tree/master/radio-stations).

Navidrome and other Subsonic servers' stations show with yours, and changes to them are
saved on the server. A new station goes to the server when it's the library you have
selected. Stations Rufin keeps stay on this device: [Rufin Connect](/docs/devices/connect)
doesn't sync them.

## Pictures and lyrics

Without a picture from the stream, a song's cover comes from MusicBrainz and the Cover Art
Archive when **External metadata lookup** is on.

Streams don't say where in a song they are, so lyrics show as plain lines, except on
LISTEN.moe, whose lyrics scroll in sync. See [Lyrics](/docs/library/lyrics).
