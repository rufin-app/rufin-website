# Downloads

A track that leaves a rule loses its download unless another rule or a manual download wants
it. A new **Format** downloads a rule's tracks again; tracks you downloaded by hand keep their
copy.

## Transcoding

A **Format** other than **Original** transcodes what you download. Jellyfin, Emby, Plex and
Subsonic servers do it themselves; when one refuses or sends another format, Rufin downloads
the original and transcodes it on this device. WebDAV and SMB files are transcoded on this
device. A song from a web address is kept as it is.

## Storage

Downloads go in a `downloads` folder in Rufin's data folder, one folder per source, unless
you pick another **Download Folder**. Files are named `Artist/Album/01-02 Title [id].ext`.

On Android, **Download on Mobile Data** is off by default, so rule downloads wait for Wi-Fi.
Downloads you start by hand go ahead.
