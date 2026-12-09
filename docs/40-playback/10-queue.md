# Queue

## Streaming

**Stream quality**, under **Preferences → Playback → Queue**, applies to Jellyfin, Emby, Plex,
Subsonic and Rufin Connect devices. A song already within it plays as it is.

**Cache streamed tracks** keeps up to 2 GB of streamed songs: the coming ones are fetched before
they play, and one streamed at its original quality is kept as it plays. It skips a server
reached at its local address.

When a server is unreachable, Rufin skips to the next song with a copy on this device.

## Queue history

**Queue history**, in the queue's tools, keeps the last 20 queues you replaced or cleared, each
at the song and position it stopped. A queue that never played isn't kept, and playing the same
album or playlist again replaces its earlier entry. The queue you bring one back over becomes
the newest entry.

**On other devices** lists what each [Rufin Connect](/docs/devices/connect) device last
played, also while that device is off. In a [room](/docs/devices/rooms), the history lists
only this device's queues, and the one you pick plays into the room.

**On servers** lists Navidrome and other Subsonic servers, which keep one queue for your
account that other apps can read too. **Save queue to server** needs every song in the queue
to come from that server.

## Auto DJ and radios

Auto DJ adds songs like the last one you queued yourself. With **Override server
recommendations** off, under **Preferences → Playback → Auto DJ**, Auto DJ and radios use your
server's own picks, such as Jellyfin's Instant Mix, first. The switch shows once you've added
Jellyfin, Emby, Plex or a Subsonic server.

Radios ask ListenBrainz for similar artists unless **External metadata lookup** is off or
[private mode](/docs/integrations/activity#private-mode) is on. For stations, see
[Internet radio](/docs/playback/radio).
