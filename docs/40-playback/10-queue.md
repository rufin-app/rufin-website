# Queue

## Streaming

**Stream quality**, under **Preferences → Playback → Queue**, applies to Jellyfin, Emby, Plex,
Subsonic and Rufin Connect devices. A song already within it plays as it is. The rest is
transcoded by the server, or for a Rufin Connect device by that device. While a song plays, its
**Details** show **Transcoded** under **Playing stream**.

**Cache streamed tracks** keeps up to 2 GB of streamed songs: the coming ones are fetched before
they play, and one streamed at its original quality is kept as it plays. It skips a server
reached at its local address.

When a server is unreachable, Rufin skips to the next song with a copy on this device.

## Queue history

The **Queues** tab, beside **Up next**, keeps the last 20 queues you replaced or cleared, each
at the song and position it stopped. A queue that never played isn't kept, and playing the same
album or playlist again replaces its earlier entry. The queue you bring one back over becomes
the newest entry.

**On other devices** lists what each [Rufin Connect](/docs/devices/connect) device last
played, also while that device is off. In a [room](/docs/devices/rooms), any entry you pick
plays into the room, from the start of its song.

**On servers** lists Navidrome and other Subsonic servers, which keep one queue for your
account that other apps can read too. **Save queue to server** needs every song in the queue
to come from that server. The **Save the queue to** switches under **Preferences → Playback →
Queue → When Rufin starts** save it there by themselves on each song change, pause and quit.

**When Rufin starts** also picks the device or server whose queue Rufin offers at start, or
restores by itself. Restored by itself, a queue loads paused, and only while you haven't
changed this device's queue since Rufin started. A server's queue counts as newer only when its
song differs from this device's, or its position by more than 5 seconds. With **Off**, Rufin
neither offers nor restores a queue, and Queue history keeps every queue.

## Auto DJ and radios

Auto DJ adds songs like the last one you queued yourself. **Server recommendations**, under
**Preferences → Playback → Auto DJ**, sets the share of songs that Auto DJ and radios take from
your server's own picks, such as Jellyfin's Instant Mix; Rufin picks the rest. At 100% Auto DJ
adds only the server's picks, fewer when the server has fewer, and picks its own only when the
server has none. The slider shows once you've added Jellyfin, Emby, Plex or a Subsonic server.

**Keep a steady tempo** goes by each song's BPM tag, or by the tempo
[audio analysis](/docs/playback/sound#audio-analysis) measured when the file has none. Songs
without a tempo are picked as before.

Radios ask ListenBrainz for similar artists unless **External metadata lookup** is off or
[private mode](/docs/integrations/activity#private-mode) is on. For stations, see
[Internet radio](/docs/playback/radio).
