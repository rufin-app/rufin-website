# Queue

## Streaming

**Stream quality**, under **Preferences → Playback → Queue**, applies to Jellyfin, Emby, Plex,
Subsonic and Rufin Connect devices. A song already within it plays as it is.

**Cache streamed tracks** keeps up to 2 GB of streamed songs: the coming ones are fetched before
they play, and one streamed at its original quality is kept as it plays. It skips a server
reached at its local address.

When a server is unreachable, Rufin skips to the next song with a copy on this device.

## Auto DJ and radios

Auto DJ adds songs like the last one you queued yourself. With **Override server
recommendations** off, under **Preferences → Playback → Auto DJ**, Auto DJ and radios use your
server's own picks, such as Jellyfin's Instant Mix, first. The switch shows once you've added
Jellyfin, Emby, Plex or a Subsonic server.

Radios ask ListenBrainz for similar artists unless **External metadata lookup** is off or
[private mode](/docs/integrations/activity#private-mode) is on. For stations, see
[Internet radio](/docs/playback/radio).
