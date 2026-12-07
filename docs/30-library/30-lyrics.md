# Lyrics

The lyrics display settings are behind the lyrics pane's **Settings** button. On Android, they
are on the **Lyrics** tab of Now Playing's settings.

## Where lyrics come from

Rufin takes the first of these that has lyrics:

1. **A file beside the track:** an `.lrc` or `.ttml` file named after the track's file, then
   after its title. For the same name, `.lrc` wins.
2. **The track's tags:** `LYRICS`, `UNSYNCEDLYRICS`, `SYNCEDLYRICS` or `UNSYNCED LYRICS`,
   ID3v2 `USLT` and `SYLT` frames, or MP4 `©lyr`. LRC or TTML text there keeps its timing, and
   timed lyrics win over plain ones in another tag. `SYLT` is read when timed in milliseconds.
3. **The server:** Jellyfin, Emby, Plex and Subsonic. OpenSubsonic servers can also send word
   timing, singers and translations.
4. **Online:** LRCLIB, NetEase, Genius and SimpMusic.

**Prefer server lyrics**, on by default, asks the server before the online services. With
**Karaoke mode** on, also the default, lyrics with word timing win over earlier ones without.
The providers are under
**Preferences → Integrations → Lyrics**; LRCLIB and NetEase are on by default.

A video's subtitles are its lyrics too: see
[Videos](/docs/library/videos#subtitles-and-chapters).

## LRC and TTML

- **Line times:** `[01:02.50]A line`
- **Word times:** `[01:02.50]<01:02.50>A <01:03.10>line`
- **Repeated lines:** `[00:12.00][00:45.00]Chorus`
- **Offset:** `[offset:+500]` shows every line 500 ms earlier.
- **Length:** `[length:03:30]` stretches the times to fit a sped-up or slowed version.
- **Instrumental:** `[au:instrumental]` with no lines.

TTML lyrics are timed word by word and can name each line's singer, with background vocals,
translations and romanizations.

## Translations and romanization

Translations come from TTML files, OpenSubsonic servers and NetEase. Rufin romanizes
Japanese, Korean, Chinese, Cyrillic, Greek, Armenian and Georgian lyrics that have no
romanization of their own. Japanese needs a one-time download.

## Saving

A timing offset lasts until the song changes unless you **Save Lyrics**. For files, **Lyrics
storage** saves an `.lrc` file beside the track by default, or embeds the lyrics in the file:
`LYRICS` in Vorbis comments and APEv2, `USLT` in ID3v2, replacing the file's other lyrics
tags. WAV and AIFF can't hold them. Jellyfin keeps lyrics on the server. Emby, Plex and Subsonic
tracks save to their file through [Local File Access](/docs/sources#local-file-access). To add
lyrics a track has none of, or to search from the web UI, use the **Lyrics** page of **Edit
metadata**.

**Save lyrics automatically**, off by default, saves lyrics found online. **Preferences →
Storage → Lyrics** set to **Download Automatically** fetches every server track's lyrics ahead
of time.
