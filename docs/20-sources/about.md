# Sources

A source is where the library comes from: folders on this device, a WebDAV or SMB share, or a
Jellyfin, Emby, Plex, Navidrome or other Subsonic server.

Rufin indexes the whole library to its catalog either way. Therefore, browsing offline works seamlessly. Playing still needs the server, unless the track
is [downloaded](/docs/library/downloads) or found through [Local File Access](#local-file-access). 

## What Rufin keeps

Where a server can't store something, Rufin keeps it. 

| | Local, WebDAV, SMB | Jellyfin | Emby | Plex | Subsonic |
| --- | --- | --- | --- | --- | --- |
| Favorites | Rufin | Server | Server | Rufin | Server |
| Ratings | Rufin, and the files if you choose | Server | Rufin | Server | Server; half stars Rufin |
| Playlists | Rufin, and playlist files | Server | Server | Server | Server |
| Tag edits | The files | Server | Server | Server | Mapped files |
| Lyrics edits | The files | Server | Mapped files | Mapped files | Mapped files |

Regardless of the server, you can create a playlist that is kept by Rufin; which can hold tracks from all sources. Smart playlists route is Rufin only, Navidrome/Plex smart playlists are imported to Playlists route.

"Mapped files" needs [Local File Access](#local-file-access). Changes made while the server is
out of reach are sent once it's back. Your [listening history](/docs/integrations/activity) always stay in Rufin. **Forget Source** deletes what Rufin keeps for that source, favorites and ratings included.

## Keeping up with changes

Rufin keeps the selected source up to date; another source catches up when you select it.
**Resync Library** doesn't make a server scan its files.

## Files Rufin reads

Local, WebDAV and SMB sources keep every file Rufin can play:

- **Audio and video:** any file GStreamer can decode, and DSF and DSDIFF with their tags. A
  file with a picture is a [video](/docs/library/videos). A video beside a track and named after
  it pairs with that track.
- **CUE sheets:** a `.cue` file splits its audio files into tracks, using `TITLE`, `PERFORMER`,
  `REM DATE`, `FILE` and `INDEX 01`. Sheets must be UTF-8 and at most 1 MB. Their tracks can't
  have their tags edited since these are not separate tracks.
- **Playlists:** M3U, M3U8, PLS and XSPF files become [playlists](/docs/library/playlists).
- **Lyrics:** embedded in the file, or an `.lrc` or `.ttml` file beside it.
- **Subtitles:** `.srt`, `.vtt`, `.ass` and `.ssa` files beside a video, and text subtitle
  tracks in Matroska files.
- **Artwork:** embedded pictures, then a folder image named `cover`, `folder`, `front` or
  `album`, in that order, or the folder's only image. JPEG, PNG, WebP, JPEG XL, GIF, APNG, BMP
  and TIFF all work.

Archives, temporary files, WavPack correction files (`.wvc`) and programs are skipped. On
Windows and macOS, online-only files in a cloud folder aren't opened, so a scan doesn't download
them. [How files are grouped](/docs/library#how-files-are-grouped) covers the tags Rufin uses
for albums and artists.

## Local File Access

When a server's music files are also on this device, on the same disk or a mounted share,
tracks play from disk, and tag and lyrics edits the server can't take are written to the files.

It's in the server's settings under **Preferences → Library**, at **Local File Access**
(**Local File Mapping** on Android). Each folder you add there holds the files under one
**Server Folder**, which Rufin fills in from the files it finds; typing one suggests the
server's library folders. A server whose libraries sit in different places gets a folder for
each. A track takes the folder with the closest server folder, so a folder inside another can
be somewhere else on this device.

A folder that is gone, empty or not answering, such as a share that isn't mounted, streams its
tracks instead, and offline pages leave that server out. Rufin looks again when it starts, when
the network changes and when you come back to the app.

A mapped file plays only when its size matches what the server reports, so a different file
under the same name streams instead.
