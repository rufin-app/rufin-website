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
- **Jellyfin and Emby:** the server lists music videos from a library of the **Music Videos** type, separate from the Music library. You need to set this library outside of the folder your Music is, because Jellyfin will have your root folder labelled as a music library, which makes videos not show up there. Nothing is needed in Rufin beyond the server you already added: it reads the Music and the Music Videos libraries the account can see, and a library added later shows up with the next sync. 
- **Plex:** Plex keeps a music video as an extra of its track, not as an item of its own. It shows as the track's extra when the file sits beside the track and is named after it with a suffix such as `-video`, with local media assets on for the library; [Plex's guide](https://support.plex.tv/articles/205568377-adding-local-artist-and-music-videos/) has the details. Rufin plays the extra Plex lists first for the track, and finds a new one with the next sync
- **OpenSubsonic:** these servers list no videos. A track from one can still pair by hand with a video from another source.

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

## Subtitles, audio tracks and chapters

Fullscreen has a **Subtitles and audio** menu:

- **Off:** nothing on the picture
- **Lyrics:** the track's synced lyrics, one line at a time. With word-timed lyrics and karaoke on, each word fills in as it is sung
- **A video's subtitles:** each of its subtitles, by its file or track name, shown as the lyrics line
- **A subtitle track the player draws:** a track of the file Rufin leaves to the player, as described below
- **Audio:** the file's audio tracks, when it has more than one

### Subtitles as lyrics

A video's text subtitles show the way lyrics do: on the picture one line at a time, and
whole in the lyrics pane. With **Romanization** or **Translations** on in the lyrics settings,
each line's romanization and translation sit under it, and karaoke timing in an ASS file
fills in each syllable as it is sung. See [Readings and translations](/docs/lyrics#readings-and-translations).
A line leaves the picture when it ends.

Rufin reads them when it scans the library:

- **Files beside the video:** `.srt`, `.vtt`, `.ass` and `.ssa` files named after the video, optionally with a language before the extension, as in `Song.srt` or `Song.en.srt`, in any library folder, WebDAV or Samba
- **Tracks inside the video:** the SubRip and ASS tracks of an MKV file in a local library folder
- **From the server:** the text subtitles Jellyfin and Emby keep for a video, and Plex's subtitle files beside a video

### Subtitles the player draws

Some subtitles keep their own look, and the player draws them into the picture:

- **Picture subtitles:** Blu-ray, DVD and DVB subtitle tracks
- **Typeset ASS tracks:** an ASS track inside a video that places, turns or draws its text, as sign translations do
- **Tracks inside a video elsewhere:** a video's own subtitle tracks on WebDAV, Samba or an Android folder, which Rufin cannot read while it scans

An ASS file beside a video that places its text shows as plain lines at the foot of the
picture, as the player only draws typeset ASS from inside a video.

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
- **Preferred subtitle language:** a video starts with its subtitles in this language (`en`, `eng`, `ja`). Where it has subtitles shown as lyrics, a track of the file in that language is picked only when the player draws it

Seek bar previews are kept under **Preferences**, **Storage**, **Video previews**, where
they can be cleared.

- **Between tracks:** a video starts and ends with a short gap, also with gapless playback on. Crossfade fades the sound and changes the picture as the fade starts
