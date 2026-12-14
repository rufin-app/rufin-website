# Jellyfin & Emby

Favorites, playlists, play counts, and tag and artwork edits are saved on the server, so they
match your other apps. Jellyfin stores ratings, half stars included. Emby has no numeric
ratings, so Rufin keeps them.

Lyrics come from the server. Jellyfin takes edited lyrics. Emby can't, so Rufin writes them to
the file through [Local File Access](/docs/sources#local-file-access). On Jellyfin, a video's
text subtitles show as its lyrics,  Rufin converts fetched lyrics to a subtitle and uploads it as a subtitle to the server.

## Server features

While the server is your current source, its other apps can control Rufin like any of their
sessions. Radios take the server's Instant Mix for their share of
[**Server recommendations**](/docs/playback/queue#auto-dj-and-radios).

With **Allow permanently deleting tracks** on, under **Preferences → Advanced**, deleting a
track asks the server to delete it.
