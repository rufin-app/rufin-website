# Playlists

## Where a playlist lives

Jellyfin, Emby, Plex and OpenSubsonic servers keep their own playlists. Jellyfin and Plex
playlists can't hold a track twice.

Rufin keeps the playlists of Local, WebDAV and SMB sources, and any you choose to keep in
Rufin when you create them. Those can mix sources and sync over
[Rufin Connect](/docs/devices/connect), but no server sees them. Folders can't hold folders.

## Playlist files

Rufin imports and exports M3U, M3U8, PLS and XSPF. Android has no export: to write a playlist
to a file there, link it to a new file under **Linked file** in the playlist editor.

An entry names a file by its path, and plays when the library has a file there. A path
relative to the playlist file's folder works on any device that holds the same folders. A
full path from another device matches only when the folders are in the same place on both.

On desktop, a file outside your music folders plays from where it is. On Android, only files
in your music folders play. An entry whose file is missing stays in the playlist and plays
once the file is in the library.

With **Path format** set to **Automatic**, a file entry is relative when the track is in the
playlist file's folder or below it, and a full path otherwise.

An imported playlist stays linked to its file, so a change on either side reaches the other.
On Android, **Import Playlist** makes a copy instead. Rufin also imports and links the
playlist files it finds in Local, WebDAV and SMB libraries. Deleting one of those playlists
keeps its file, and Rufin doesn't import it again.

## Smart playlists

Smart playlists are Rufin's own on every source and sync over Rufin Connect. Play counts and last plays are the server's on a server, and Rufin's own listens on Local,
WebDAV and SMB. **Plays from** counts Rufin's listens only.
