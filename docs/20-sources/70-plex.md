# Plex

Ratings, half stars included, playlists, play counts, and tag and artwork edits are saved on
the Plex server. Plex has no favorites, so Rufin keeps those. Lyrics come from Plex.
Plex can't take edited lyrics, so Rufin writes them to the file through
[Local File Access](/docs/sources#local-file-access).

With Plex Home, each source belongs to one profile.

Plex smart playlists are imported as regular playlists route, though Rufin offers editing their rules client-side.

## Server features

Plex's Home sections, mixes included, show on Rufin's Home. Radios take Plex's similar tracks,
albums and artist stations for their share of
[**Server recommendations**](/docs/playback/queue#auto-dj-and-radios).

Plex players on your network and your account show up as outputs you can
[cast to](/docs/playback/output#casting). With **Allow permanently deleting tracks** on, under
**Preferences → Advanced**, deleting a track asks the server to delete it.

## Music video extras

A track's music video extra plays in the track's place, as a
[paired video](/docs/library/videos). Plex attaches one when the video sits beside the track,
named after it with `-video`, as its
[guide](https://support.plex.tv/articles/205568377-adding-local-artist-and-music-videos/)
describes. Other extras, such as concerts, interviews and behind-the-scenes videos, don't show
in Rufin.
