# Sound

These settings are under **Preferences → Playback** and **Preferences → Equalizer**. The ones
you'd change while listening are also under **Settings** in the bottom bar on desktop, and in
the full-screen player on Android. Crossfade, fades, loudness normalization, the equalizer,
effects and speed are off during [bit-perfect playback](/docs/playback/bit-perfect).

Skipping a song always cuts straight to the next one, and songs shorter than the fade plus a
second don't crossfade.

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
largest boost, so the equalizer doesn't clip. With **Use for this output**, the output keeps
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
**Apply**. On Plex and Rufin Connect devices, the receiver controls the sound. See
[Output & casting](/docs/playback/output).
