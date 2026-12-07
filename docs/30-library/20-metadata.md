# Metadata

## Editing

For files, list fields split values at `;`, genres also
at `,`, and each value is written as its own tag. Tracks from CUE sheets can't be edited.

## Where edits go

- **Local folders, WebDAV and SMB:** Rufin writes into the file, in the formats below.
- **Jellyfin and Emby:** Rufin writes to the server.
- **Plex:** Rufin writes to the server, only on servers you own, and locks each field it writes.
  Album, album artists and MusicBrainz IDs can't be edited.
- **Navidrome and OpenSubsonic:** Rufin writes the track's file through
  [Local File Access](/docs/sources#local-file-access), and the change shows once the server
  rescans.

## File formats

| Format | Tags | Embedded artwork | Embedded lyrics |
|---|---|---|---|
| MP3 | ID3v2.4 | Yes | Yes |
| AAC | ID3v2.4 | Yes | Yes |
| AIFF | ID3v2.4 | Yes | No |
| WAV | ID3v2.4 | Yes | No |
| FLAC | Vorbis comments | Yes | Yes |
| Ogg Vorbis | Vorbis comments | Yes | Yes |
| Opus | Vorbis comments | Yes | Yes |
| Speex | Vorbis comments | Yes | Yes |
| MP4, M4A | MP4 atoms | Front cover only | Yes |
| APE | APEv2 | Yes | Yes |
| WavPack | APEv2 | Yes | Yes |
| Musepack | APEv2 | Yes | Yes |
| DSF, uncompressed DSDIFF | ID3v2, read only | No | No |
| Matroska, WebM, WMA and other formats | Read only | No | No |

Ratings are written as `FMPS_RATING`, plus `POPM` in ID3v2. APEv2 holds one artist picture per
file. MP4 files can't take BPM, and other images than JPEG, PNG, GIF and BMP are embedded in them
as PNG.

## Artwork

Uploads can be JPEG, PNG, GIF, WebP, TIFF, BMP or JPEG XL, up to 32 MiB. Jellyfin, Emby and Plex
keep artwork on the server. For files, **Artwork storage** either embeds the image in the tags or
saves it beside the files, keeping the name of the one already there or using `cover.jpg`.
Artist pictures are saved as `artist-<name>.jpg`.

### Missing artwork

Missing album covers come from the Cover Art Archive. A missing artist picture comes from the
artist's own images, then an album cover, then fanart.tv and Wikimedia Commons. Fetched artwork
is never written to your files until you save it from the editor. The sources, their order and
**External metadata lookup** are under **Preferences → Integrations → Metadata**.

## MusicBrainz and AcoustID

**Search by AcoustID** sends AcoustID a fingerprint of each track, not the audio. Without a
match, Rufin falls back to a MusicBrainz search. Both need **External metadata lookup** on.
