# Downloads

A track that leaves a rule loses its download unless another rule or a manual download wants
it. A new **Format** downloads a rule's tracks again; tracks you downloaded by hand keep their
copy.

## Transcoding

A **Format** other than **Original** transcodes what you download. Jellyfin, Emby, Plex and
Subsonic servers do it themselves; when one refuses or sends another format, Rufin downloads
the original and transcodes it on this device. WebDAV and SMB files are transcoded on this
device. A song from a web address is kept as it is.

## Offline

**Offline** in the source menu, or in the source list at the top of the sidebar on Android,
sends nothing: no requests to your servers, online lookups, scrobbles, update checks,
[Rufin Connect](/docs/devices/connect), rooms, casting or downloads. Pages show only what
plays on this device: downloads, Local sources and servers whose
[Local File Access](/docs/sources#local-file-access) folders are there. Plays, favorites and ratings wait and
are sent once you turn it off. Playlist and tag edits on a server fail until then.

**Preferences → General → When the server doesn’t answer** narrows pages the same way while
the selected server is out of reach, and changes nothing else. Pages change when Rufin starts,
when you pick a source, when the network changes and when you come back to the app. Turning
**Offline** off then shows everything until the server answers again.

Tracks the stream cache holds still play offline, but pages don't list them.

## Storage

Downloads go in a `downloads` folder in Rufin's data folder, one folder per source, unless
you pick another **Download Folder**. Files are named `Artist/Album/01-02 Title [id].ext`.

On Android, **Download on Mobile Data** is off by default, so rule downloads wait for Wi-Fi.
Downloads you start by hand go ahead.
