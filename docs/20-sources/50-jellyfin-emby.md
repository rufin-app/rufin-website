# Jellyfin & Emby

Favorites, playlists, play counts, and tag and artwork edits are saved on the server, so they
match your other apps. Jellyfin stores ratings, half stars included. Emby has no numeric
ratings, so Rufin keeps them.

Lyrics come from the server. Jellyfin takes edited lyrics. Emby can't, so Rufin writes them to
the file through [Local File Access](/docs/sources#local-file-access). On Jellyfin, a video's
text subtitles show as its lyrics.

## Server features

While the server is your current source, its other apps can control Rufin like any of their
sessions. With **Override server recommendations** off, under **Preferences → Playback → Auto
DJ**, radios from a track, album, artist, genre or playlist use the server's Instant Mix, and
Rufin adds its own picks when the mix runs short.

With **Allow permanently deleting tracks** on, under **Preferences → Advanced**, deleting a
track asks the server to delete it. Music videos come from a Music Videos library on the
server, and you pair them with tracks by hand; see [Videos](/docs/library/videos).
