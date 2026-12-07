# Queue

**Clear queue** keeps the playing song, unless **Clearing queue also clears the current song**
is on, under **Preferences → Playback → Queue**. With shuffle and **Repeat all** on, each pass
gets a new order.

## Streaming

**Stream quality**, under **Preferences → Playback → Queue**, applies to Jellyfin, Emby, Plex,
Subsonic and Rufin Connect devices. A song already within it plays as it is. Android has a
separate **Stream quality on mobile data**.

**Cache streamed tracks**, on by default, fetches the next three songs before they play and
keeps played ones, up to 2 GB. It covers every source but local folders, and skips a server
reached at its local address. On mobile data, Android fetches one song ahead, set by **Tracks
ahead on mobile data**. **Preferences → Storage → Clear stream cache** empties it.

## Auto DJ

Auto DJ, on by default, adds songs like the last one you queued yourself when the queue is
about to end. It doesn't follow a radio station, and after **Clear queue** it waits for the
kept song to end.

Its settings, under **Preferences → Playback → Auto DJ**, also apply to radios. **Override
server recommendations** is on by default, so Rufin picks the songs. With it off, your
server's own picks, such as Jellyfin's Instant Mix, come first and Rufin fills in what they
leave short. The switch shows once you've added Jellyfin, Emby, Plex or a Subsonic server.

## Radios

A radio made from a song, album, artist, genre or playlist adds 20 songs like it, from the
seed's source first, then the library you have selected, and differs each time. Rufin asks
ListenBrainz for similar artists unless **External metadata lookup** is off or
[private mode](/docs/integrations/activity#private-mode) is on. For stations, see
[Internet radio](/docs/playback/radio).

## When playback stops

The sleep timer pauses after a time, up to 240 minutes, or after a number of songs, up to 100.
On Android the limits are 120 minutes and 20 songs. A time fades out over its last 10 seconds,
unless **Finish the last track** lets the song end first.

**Skip unplayable tracks**, on by default under **Preferences → Playback → Queue**, moves
past songs that are missing or fail to play, stopping after five in a row. When a server is
unreachable, Rufin plays the next song with a copy on this device.
