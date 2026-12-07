# Queue

**Clear queue** keeps the playing song, unless **Clearing queue also clears the current song**
is on, under **Preferences → Playback → Queue**. With shuffle and **Repeat all** on, each pass
gets a new order. **Stream quality**, in the same place, applies to Jellyfin, Emby, Plex,
Subsonic and Rufin Connect devices.

## Auto DJ

Auto DJ, on by default, adds songs like the last one you queued yourself when the queue is
about to end. It doesn't follow a radio station.

Its settings, under **Preferences → Playback → Auto DJ**, also apply to radios. **Skip
low-rated tracks** leaves out songs rated two stars or lower. With **Override server
recommendations** off, your server's own picks, such as Jellyfin's Instant Mix, come first.

## Radios

A radio made from a song, album, artist, genre or playlist adds 20 songs like it, from the
seed's source first, and differs each time. ListenBrainz isn't asked in
[private mode](/docs/integrations/activity#private-mode). For stations, see
[Internet radio](/docs/playback/radio).

## When playback stops

The sleep timer runs up to 240 minutes and fades out over 10 seconds.

**Skip unplayable tracks**, on by default under **Preferences → Playback → Queue**, moves
past songs that are missing or fail to play, stopping after five in a row. When a server is
unreachable, Rufin plays the next song with a copy on this device.
