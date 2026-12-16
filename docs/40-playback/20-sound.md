# Sound

These settings are under **Preferences → Playback** and **Preferences → Equalizer**. The ones
you'd change while listening are also under **Settings** in the bottom bar on desktop, and in
the full-screen player on Android. Crossfade, fades, loudness normalization, the equalizer,
effects and speed are off during [bit-perfect playback](/docs/playback/bit-perfect).

## Crossfade

While crossfade is on, skipping to another song fades over a second, and songs shorter than
the fade plus a second don't crossfade. Songs of one album are never cut short. Two songs
crossfade only when they have the same sample rate and channels; any other pair plays one
after the other, each in its own format.

**Adaptive**, under **Crossfade behavior**, fits each join to the two songs. It follows the
autocue of [Liquidsoap](https://www.liquidsoap.info) and reads what
[audio analysis](#audio-analysis) measured, so Rufin asks to turn analysis on:

- The next song starts where the current one drops 7 LU under its own loudness, and the current
  one fades out from there. A song that ends suddenly isn't faded.
- An ending that would overlap for longer than **Longest crossfade** is cut short there.
- A song begins where it first comes within 34 LU of its loudness and ends where it last was
  within 42 LU, so a very quiet lead-in or tail isn't played.
- A song that isn't analysed yet crossfades as **Fixed** does.

## Audio analysis

**Audio analysis**, under **Preferences → Playback → Audio**, measures a song's loudness, its
tempo, its seekbar waveform and where it begins and ends, in one pass over its audio.

- A song is read from its copy on this device when there is one: its file, a download, or a
  copy the stream cache keeps. Otherwise Rufin reads it from the server at your stream quality,
  and never over a metered network.
- Results are kept by the audio itself, so the same audio in another source isn't measured
  again.
- The **Waveform seekbar** shows what analysis stored. With analysis off, or for a streamed
  song on a metered network, the seekbar stays plain.

## Loudness

- **ReplayGain:** uses ReplayGain tags or Opus R128 gain from your files, or the values your
  server reports, against a −18 LUFS reference.
- **EBU R128:** Rufin measures each song itself. That decodes every song in the selected
  source, so Rufin asks first.

When a song lacks the value for the **Normalization scope**, Rufin uses the other scope. Each
mode also falls back to the other's values: ReplayGain to Rufin's measurements, EBU R128 to
ReplayGain tags. A song with no value at all plays unchanged. Normalization never pushes a song
past 0 dBFS at its peak, and a song with no known peak is only turned down.

For local folders, WebDAV and SMB, **Write EBU R128 tags to files**, under **Preferences →
Advanced**, saves the measurements as `R128_TRACK_GAIN` and `R128_ALBUM_GAIN`, which FLAC,
Ogg Vorbis and Opus files can hold. Tracks from CUE sheets are skipped.

## Equalizer

**Automatic headroom** (**Automatic preamp** on Android) lowers the preamp by your curve's
largest boost, so the equalizer doesn't clip. What still goes past full scale after the
volume, with a manual preamp for one, is limited instead of clipped. With **Use for this output**, the output keeps
its own equalizer and effects; presets stay shared.

**Bass** and **Treble** are ±12 dB shelves at 100 Hz and 10 kHz. **Crossfeed** is bs2b at its
default level, for stereo only.

### AutoEQ and Equalizer APO

Search [AutoEQ](https://github.com/jaakkopasanen/AutoEq) in **Manage** for your headphones'
correction curve. When an output's name matches a model AutoEQ knows, Rufin offers it by
itself. Rufin downloads AutoEQ's headphone list from GitHub at most once a week.

Presets import and export as Rufin JSON or Equalizer APO text. APO import reads `Preamp`,
`Filter` and `GraphicEQ` lines, and a `GraphicEQ` curve becomes the 31-band layout.
Per-channel filters, `Include`, `Copy`, `Delay`, `Convolution`, `Eval` and conditions aren't
supported.

## While casting

Crossfade, loudness normalization, speed and pitch are off while you cast. On Google Cast and
UPnP devices, Rufin applies the equalizer and sends the result as MP3 or FLAC, picked next to
**Apply** at the bottom of the equalizer (**Encoding** on Android). Changes wait until you press
**Apply**. On Plex and Rufin Connect devices, the receiver controls the sound. In a
[browser](/docs/devices/web-ui#playing-in-the-browser) and on a renderer that plays
[through Rufin](/docs/playback/output#play-through-rufin), everything here works as on **This
device**.
