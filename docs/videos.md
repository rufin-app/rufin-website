# Videos

Rufin plays video files as part of your library: music videos, concert recordings, or a
video that belongs to one track.

## What counts as a video

- **A video file:** any file with a picture in a library folder or on a server shows up as a track, marked with a camera before its artist. Its cover is a frame of the video
- **A paired video:** a track can have one video that plays in its place. The track keeps its own tags, cover, plays and ratings
- **No artist tag:** a video without one takes the artist the tracks in its folder share

## What each source needs

| Source | Video files as tracks | A track's video |
| --- | --- | --- |
| Local, WebDAV, Samba | Any video file in a library folder | By name, or by hand |
| Jellyfin, Emby | The server's Music Videos libraries | By hand |
| Plex | Not listed | The track's music video extra, or by hand |
| OpenSubsonic | Not listed | By hand, with another source's video |

- **Local, WebDAV, Samba:** nothing to set up. Put videos in a folder Rufin scans; to pair one, name it after its track as described under [Pairing a track with a video](#pairing-a-track-with-a-video)
- **Jellyfin and Emby:** the server lists music videos from a library of the **Music Videos** type, separate from the Music library. Nothing is needed in Rufin beyond the server you already added: it reads the Music and the Music Videos libraries the account can see, and a library added later shows up with the next sync. The server does not link a music video to a track, so pair them by hand
- **Plex:** Plex keeps a music video as an extra of its track, not as an item of its own. It shows as the track's extra when the file sits beside the track and is named after it with a suffix such as `-video`, with local media assets on for the library; Plex's guide on local music videos has the details. Rufin plays the extra Plex lists first for the track, and finds a new one with the next sync
- **OpenSubsonic:** these servers list no videos. A track from one can still pair by hand with a video from another source

A pair made by hand can cross sources: a track in one with a video in another.

## The Video button

The camera in the bottom bar, before the album, turns videos on or off for everything
you play. It shows whenever the playing track has a video.

- **On** (the default): a video file plays with its picture, and a track with a paired video plays that video, with the video's own sound, from where the track is
- **Off:** a video file plays its sound only, and a paired track plays as the track

Switching while something plays keeps your position. Now Playing has the same toggle on
desktop and in the browser. On Android the toggle is in the mini player and in Now
Playing's bottom row, left of Share.

## Where the picture plays

One place at a time, whichever is open:

1. **Fullscreen:** the picture alone, over the whole window
2. **Now Playing:** in place of the cover, at the video's own shape
3. **Right sidebar:** in the visualizer's place, when **Show in right sidebar** is on
4. **Bottom bar:** in place of the cover

When the window is small enough to be the mini player, the picture takes the place of the
track's details.

Open fullscreen by clicking the picture in Now Playing, or with the button in the corner
of the picture in Now Playing and the sidebar. Leave it with `Esc`, a double click, or
its own button. The title and controls hide while the pointer rests.

On Android, tapping the picture in Now Playing opens fullscreen, and leaving the app
while a video plays keeps it in a small picture-in-picture window. **Picture-in-picture**
under **Preferences**, **Playback**, **Video**, and in Now Playing's settings, turns that
off. In fullscreen, double
tap a side to seek ten seconds, and drag up or down on the left for brightness and on the
right for volume.

The browser client shows no picture. It has the cover, the Video button, the marks and
pairing.

## Subtitles, audio tracks and chapters

Fullscreen has a **Subtitles and audio** menu:

- **Off:** nothing on the picture
- **Lyrics:** the track's synced lyrics, one line at a time. With word-timed lyrics and karaoke on, each word fills in as it is sung
- **A subtitle track:** one of the file's own, or a subtitle file beside the video with the same name (`.srt`, `.ass`, `.ssa`, `.vtt`, optionally with a language before the extension, as in `Song.en.srt`)
- **Audio:** the file's audio tracks, when it has more than one

The lyrics line also shows on the picture in Now Playing while the lyrics pane is
closed, and in the sidebar when lyrics and visualizer are combined.

Chapters are marked on the fullscreen seek bar and named in its preview. Hovering a seek
bar, or dragging it on Android, previews the picture at that place, once Rufin has made
the previews for the video that plays.

## Pairing a track with a video

**By name**, in a local, WebDAV or Samba library: put the video in the track's folder
and start its name with the track's file name. What follows must be nothing, or begin
with a space, a dash or a bracket.

| Track | Video | Pairs |
| --- | --- | --- |
| `01 - Song.flac` | `01 - Song.mp4` | Yes |
| `01 - Song.flac` | `01 - Song-video.mkv` | Yes |
| `01 - Song.flac` | `01 - Song (Official Video).mp4` | Yes |
| `01 - Song.flac` | `01 - Song [dQw4w9WgXcQ].webm` | Yes |
| `01 - Song.flac` | `01 - Song-live.mp4` | No |
| `01 - Song.flac` | `01 - Songs.mp4` | No |

- **Not paired:** videos ending in `-live`, `-concert`, `-interview` or `-behindthescenes` belong to the artist and stay tracks of their own
- **More than one match:** the video named exactly as the track wins, then any other, then one ending in `-lyrics`
- **In lists:** a video paired this way is not listed by itself. It plays through its track

**By hand**, in any source: a track's menu has **Pair with a video**, a video's has
**Pair with a track**, and a paired track's has **Remove video**. The picker lists every
source's videos, the same artist's first, and names each one's source. A pair you make hides nothing. Removing a
pair that came from a name or from the server keeps it removed.

**From the server:** on Plex, a track's music video is its pair.

Pairs you make or remove sync to your other devices over Rufin Connect and are part of
backups.

## Finding videos

- **Videos filter:** in a track list's filters, keeps video files and tracks with a paired video
- **Artist page:** a **Videos** button after the album and track counts opens the artist's tracks with that filter on
- **Marks:** rows and the queue show the camera before the artist

## Preferences

Under **Preferences**, **Playback**, **Video**:

- **Show video:** off plays videos as audio and hides the marks, the Video button and the pairing entries
- **Show in right sidebar:** the picture replaces the visualizer there. The bottom bar's playback settings have the same switch
- **Lyrics on the picture:** the lyrics line described above
- **Preferred subtitle language:** a video starts with its subtitle track in this language, written as the file names it (`en`, `eng`, `ja`)

Seek bar previews are kept under **Preferences**, **Storage**, **Video previews**, where
they can be cleared.

## Good to know

- **Servers send the file itself:** a video streams in its original quality, whatever the stream quality setting says, because a server's encoding of it is sound only
- **Switching has a short gap:** turning the picture on or off, or picking another subtitle or audio track, restarts the video where it is
- **Between tracks:** a video starts and ends with a short gap, also with gapless playback on. Crossfade fades the sound and changes the picture as the fade starts
