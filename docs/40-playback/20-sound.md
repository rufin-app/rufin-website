# Sound

Rufin plays songs back to back without a gap and evens out their loudness. Here's how to
change that, and how to use the equalizer.

These settings are under **Preferences → Playback** and **Preferences → Equalizer**. The ones
you'd change while listening are also under **Settings** in the bottom bar on desktop, and in
the full-screen player on Android. Crossfade, fades, loudness normalization, the equalizer,
effects and speed are off during [bit-perfect playback](/docs/playback/bit-perfect).

## Between songs

Pick a **Transition mode** under **Preferences → Playback → Queue**:

- **Gapless:** the next song starts with no gap, so live albums and mixes play without a
  break. This is the default.
- **Crossfade:** an equal-power fade between songs, 1 to 30 seconds long (5 by default).

With crossfade on, **Skip same-album crossfade** keeps songs gapless when they share the
album and album artist. Skipping a song always cuts straight to the next one, and songs
shorter than the fade plus a second don't crossfade.

**Audio fade on play/pause**, on by default under **Preferences → Playback → Audio**, adds a
300 ms fade when you pause or resume.

## Loudness

Some albums are mastered much louder than others. **Loudness normalization**, under
**Preferences → Playback → Audio**, evens them out:

- **ReplayGain:** uses ReplayGain tags or Opus R128 gain from your files, or the values your
  server reports, against a −18 LUFS reference. This is the default.
- **EBU R128:** Rufin measures integrated loudness and true peak itself, and brings songs to
  the **Target loudness**, −23 LUFS by default. Measuring decodes every song in the selected
  source, so Rufin asks first.
- **Off**

**Normalization scope** is **Album** by default, which keeps the dynamics between an album's
songs, or **Track**. When a song lacks the value for one scope, Rufin uses the other. Each
mode also falls back to the other's values: ReplayGain to Rufin's measurements, EBU R128 to
ReplayGain tags. A song with no value at all plays unchanged.

Normalization never pushes a song past 0 dBFS at its peak. A song with no known peak is only
turned down.

For local folders, WebDAV and SMB, **Write EBU R128 tags to files**, under **Preferences →
Advanced**, saves the measurements as `R128_TRACK_GAIN` and `R128_ALBUM_GAIN`, which FLAC,
Ogg Vorbis and Opus files can hold. Tracks from CUE sheets are skipped. **Preferences →
Storage → Clear EBU R128 cache** forgets the measurements.

## Equalizer

Turn the equalizer on under **Preferences → Equalizer**, or from **Settings** while
listening.

- **Graphic:** 10, 18 or 31 bands, each from −24 to +12 dB. Changing the layout refits your
  curve to the new bands.
- **Parametric:** up to 64 bands of peak, low and high shelf, low, high and band pass, notch
  or all-pass, with width as Q or in Hz.

**Automatic headroom** (**Automatic preamp** on Android) lowers the preamp by your curve's
largest boost, so the equalizer doesn't clip. Turn it off to set the **Preamp** yourself. The
peak meter shows **Clipping** when the output goes over.

Rufin has 11 built-in presets. Adjust one and choose **Save preset** to keep it. **Manage**
renames, duplicates, exports and deletes your presets.

Tick **Use for this output** to give the current output its own equalizer, preset and
effects. Presets stay shared across outputs.

### AutoEQ and Equalizer APO

[AutoEQ](https://github.com/jaakkopasanen/AutoEq) has correction curves for thousands of
headphones. Search for yours in **Manage**, and Rufin saves its curve as a preset and turns
it on for this output. When an output's name matches a model AutoEQ knows, Rufin offers it by
itself. Rufin downloads AutoEQ's headphone list from GitHub at most once a week.

Presets import and export as Rufin JSON or Equalizer APO text, from a file or the clipboard.
APO import reads `Preamp`, `Filter` and `GraphicEQ` lines, and a `GraphicEQ` curve becomes the
31-band layout. Per-channel filters, `Include`, `Copy`, `Delay`, `Convolution`, `Eval` and
conditions aren't supported.

### Audio effects

- **Bass** and **Treble:** ±12 dB shelves at 100 Hz and 10 kHz
- **Crossfeed:** bs2b at its default level, for stereo only
- **Balance** and **Mono**

## Speed and pitch

**Playback speed** goes from 0.5× to 2× in 0.05 steps, under **Preferences → Playback →
Audio** and in **Settings** while listening. **Preserve pitch**, on by default, time-stretches
instead of resampling, so voices keep their pitch. Crossfades keep their length at any speed.

## While casting

Crossfade, loudness normalization, speed and pitch are off while you cast. On Google Cast and UPnP devices, Rufin
applies the equalizer and sends the result as MP3 or FLAC, picked next to **Apply** at the
bottom of the equalizer (**Encoding** on Android). Changes wait until you press **Apply**. On
Plex and Rufin Connect devices, the receiver controls the sound. See
[Output & casting](/docs/playback/output).
