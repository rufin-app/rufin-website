# Videos

## What counts as a video

A file with a moving picture and sound is a video track. A track can also have a paired video
that plays in its place, while the track keeps its tags, lyrics, plays and ratings.

- **Local folders, Android folders, WebDAV and SMB:** videos in a folder Rufin scans.
- **Jellyfin and Emby:** videos in a library of the **Music Videos** type. They're on no album,
  so an artist page lists them under **Other tracks**. One the server hasn't scanned yet plays
  as a song until it does.
- **Plex:** a track's
  [music video extra](https://support.plex.tv/articles/205568377-adding-local-artist-and-music-videos/)
  becomes its paired video.
- **Navidrome and OpenSubsonic:** no videos.

A video starts and ends with a short gap, even with gapless playback.

## Pairing

In local folders, Android folders, WebDAV and SMB, a video in the track's folder pairs by name
when its name starts with the track's file name, followed by nothing or by a space, `-`, `(` or
`[`. So `01 - Song (Official Video).mp4` pairs with `01 - Song.flac`, and `01 - Songs.mp4`
doesn't. Names are case-sensitive. Names ending in `-live`, `-concert`, `-interview` or
`-behindthescenes` stay separate videos.

Pairs made by hand can cross sources, and they sync over Rufin Connect.

## Subtitles and chapters

Text subtitles work like lyrics, with
[translations and romanization](/docs/library/lyrics#translations-and-romanization). Rufin
reads:

- `.srt`, `.vtt`, `.ass` and `.ssa` files named after the video, optionally with a language
  code, as in `Song.en.srt`. **Preferred subtitle language**, under **Preferences → Playback →
  Video**, picks by that code.
- SubRip, WebVTT and ASS tracks inside MKV and WebM files in local folders.
- Text subtitles from Jellyfin, Emby and Plex.

Blu-ray, DVD and DVB picture subtitles, and ASS tracks inside a video, keep their own look. A
paired track shows its own lyrics instead. Other audio tracks are under the subtitles button in
fullscreen.
