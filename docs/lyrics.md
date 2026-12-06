# Lyrics

Rufin shows a track's lyrics in the lyrics pane, in fullscreen and on a video's picture.
Lyrics with times follow the song line by line, and with word times, word by word.

## Where lyrics come from

1. **Beside the track:** an `.lrc` or `.ttml` file named after the track's file or its
   title, in the same folder (`01 - Song.lrc`, `Song.ttml`). When both kinds are there, the
   `.lrc` wins
2. **In the track's tags:** `LYRICS`, `UNSYNCEDLYRICS`, `SYNCEDLYRICS` or `UNSYNCED LYRICS`,
   ID3v2 `USLT` and `SYLT` frames, or MP4 `©lyr`. Timed lyrics win over plain ones in another
   tag. `SYLT` is read when it is timed in milliseconds
3. **From the server:** the lyrics Jellyfin, Emby, Plex and OpenSubsonic servers keep for a
   track, with singers and translations where the server has them
4. **Online:** with **External lyrics lookup** on, under **Preferences**, **Integrations**,
   **Lyrics**. **Providers** sets which services are asked and in what order: LRCLIB,
   NetEase, Genius and SimpMusic, with LRCLIB and NetEase on by default. **Prefer server
   lyrics** asks the server before the providers

A file beside the track wins over lyrics in its tags. **Search lyrics** in the lyrics pane
looks a song up by hand, and **Clear fetched lyrics for this track** stops Rufin looking
it up again.

A video's subtitles show as its lyrics too: see [Videos](/docs/videos#subtitles-audio-tracks-and-chapters).

## LRC files

- **Line times:** `[01:02.50]A line` shows the line at 1:02.5
- **Word times:** `[01:02.50]<01:02.50>A <01:03.10>line` fills in each word as it is sung,
  with karaoke on
- **A line sung more than once:** `[00:12.00][00:45.00]Chorus` shows the line at each of
  its times
- **Offset:** `[offset:+500]` moves every line 500 ms earlier, and `[offset:-500]` later
- **Length:** `[length:03:30]` names the length of the recording the lyrics were timed to.
  On a sped-up or slowed version, nightcore for one, the lines stretch to fit it. Lengths
  within 3% of each other count as the same recording

## TTML files

TTML lyrics time each word, and show which singer sings each line:

- **Singers:** each line keeps its singer, the first person named leading
- **Background vocals:** they show beside the words of their line, timed as well
- **Translations and romanizations:** those the file carries show as described under
  [Readings and translations](#readings-and-translations)

## Readings and translations

In the lyrics pane's **Settings**, under **Language and readings**:

- **Furigana:** the readings of Japanese kanji, over the words
- **Romanization:** the romanization of each line, under it:
  - **Japanese:** word by word, from a dictionary Rufin downloads the first time
  - **Korean:** by the Revised Romanization, with the sound changes between syllables
    (합니다 is *hamnida*, 신라 is *silla*)
  - **Chinese:** pinyin with tone marks. A character with more than one reading takes its
    most common one, which is sometimes not the one sung
  - **Cyrillic, Greek, Armenian and Georgian:** letter by letter
  - Lyrics that carry their own romanization show that one instead
- **Translations:** **In place of the lyrics**, or **Below each line**, in the
  **Translation language**. A video's subtitles in that language are a translation for its
  subtitles in another

## The offset

The **Lyrics offset (ms)** button in the lyrics pane moves timed lyrics earlier or later
in one go:

- **Drag the ruler**, or **pick a line as it starts** to set the offset from it
- **Save Lyrics** keeps the offset, and **Reset** sets it back to zero

## Timing lines and words

**Edit lyrics** in the lyrics pane opens on **Timing**, beside **Text**, with **Cancel** and
**Save** either side of them. **Timing** times the lyrics while the song plays, and a tip under
its lines says what to do next:

- **Time line**, or `Enter`, gives the line marked **Next** the time playback is at, and
  **Next** moves on to the first line still without a time. A line's time opens to type one,
  and **Clear the time** takes it away
- **Words:** picking a line shows its tools. With **Words** on, the button becomes **Time
  word**, and each press gives the line's next word its start; a word ends where the next
  one starts, so a karaoke line takes one pass of presses
- **The waveform** above the lines scrolls under a fixed playhead. Each timed line is a
  marker: drag it to move its line, its words with it, or drag elsewhere to seek. The
  buttons in its corner zoom in and out
- **The dock** jumps back and forward 2 seconds, plays and pauses, and sets the **Playback
  speed** to 0.5×, 0.75× or 1× to time a fast song more slowly, its pitch kept. **Undo** and
  **Redo** cover every change
- **Keys** on desktop and in the browser: `Enter` times, `Space` plays or pauses, `Ctrl+Z`
  undoes, and `Ctrl+Shift+Z` or `Ctrl+Y` redoes

**Text** is the lyrics as LRC text, its times dimmed beside the words, for typing, pasting or
fixing lines. The ruler under it moves every time earlier or later, as the lyrics pane's offset
does.

Changes show in the lyrics as they are made. **Save** keeps them the way the storage
settings say; **Cancel** puts the lyrics back as they were. Lines left without a time stay
plain lines, and both views count them.

## Saving

Under **Storage** in the lyrics pane's **Settings**:

- **Save lyrics automatically:** lyrics found online are saved with the track
- **Lyrics storage:** **Save in folder**, as an `.lrc` file beside the track, or **Embed in
  track**, in its tags: `LYRICS` in Vorbis comments and APEv2, `USLT` in ID3v2. Embedding
  replaces the track's other lyrics tags

Edit lyrics saves a track's lyrics the same way.
