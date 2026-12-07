# Playlists

## Where a playlist lives

Jellyfin, Emby, Plex and OpenSubsonic servers keep their own playlists. Jellyfin and Plex
playlists can't hold a track twice.

Rufin keeps the playlists of Local, WebDAV and SMB sources, and any you choose to keep in
Rufin when you create them. Those can mix sources and sync over
[Rufin Connect](/docs/devices/connect), but no server sees them. Folders can't hold folders.

## Playlist files

Rufin imports and exports M3U, M3U8, PLS and XSPF. Android imports but doesn't export. With
**Path format** set to **Automatic**, a file entry is relative when the track is in the
playlist file's folder or below it.

An imported playlist stays linked to its file, so a change on
either side reaches the other. Rufin also imports and links the playlist files it finds in
Local, WebDAV and SMB libraries.

## Smart playlists

Smart playlists are Rufin's own on every source and sync over Rufin Connect. Play counts and last plays are the server's on a server, and Rufin's own listens on Local,
WebDAV and SMB. **Plays from** counts Rufin's listens only.
