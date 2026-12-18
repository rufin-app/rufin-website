# Bit-perfect playback

Bit-perfect playback hands each song to your DAC exactly as it decodes, and [the label](#the-label) beside the switch says when a song can't arrive that way. To do that, Rufin takes the output for itself. Since this will make the output device only usable by Rufin, your device will either fall back to another output or just don't have any sound at all for other applications; therefore this is not meant to be an always-on preference.

## Turning it on

Pick a device under **Audio output** (not **System default**) and turn on **Bit-perfect
playback** beside it. The first time, Rufin checks the output: it pauses what's playing, plays a
two-second test tone, and turns bit-perfect playback on once the tone got through. After that,
the switch turns it on and off at once. Each output device needs this for once, though on Linux the same device may need to do this again after a while.

Rufin can hold:

- **Desktop:** a sound card on Linux, an output that allows exclusive mode on Windows, and a
  Core Audio device on macOS, as long as you play on this device rather than cast. The Flatpak
  needs its device access to hold a sound card.
- **Android:** USB audio devices, such as USB DACs and USB-C headphone adapters. Rufin drives
  them with its own USB audio code, because Android's mixer resamples whatever reaches it.
  Android asks whether Rufin may use the device when it's plugged in.

## While it's on

- Other apps aren't heard on the output. On Linux, the sound card's other outputs go quiet too;
  on Android, so do calls, notifications and alarms. Rufin lets go of the output after 10 seconds
  paused, and on Linux right away when another app asks for it while Rufin isn't playing. The
  paused song, and a video's picture, stay where they were, and Rufin takes the output back when
  you play.
- The equalizer, effects, loudness normalization and speed are off. Two songs crossfade only
  when they have the same format, and the label reads **Altered: Mixed with another track**
  while they overlap. Any other pair plays gapless (when it can, see
  [Gaps between songs](#gaps-between-songs)).
- A seek starts with a short silence, then plays from exactly where you asked.
- When the device has a volume control of its own, Rufin's volume moves it, down from the level
  your system had it at when Rufin took it: at full volume Rufin plays as loud as your system did,
  never louder. If it plays silently, turn bit-perfect off and raise the device's volume on your
  system. Otherwise the level is fixed, the volume slider says **Fixed level**, and you turn it
  down on your amplifier or headphones.

### Gaps between songs

The output runs at one rate at a time, so whether the next song follows without a gap depends
on it:

- **Same rate and channels:** gapless, like any other output. Most albums stay at one rate
  throughout.
- **A lossless song at another rate,** say a 44.1 kHz album after a 96 kHz one: the current song
  plays to its end, then the output switches rate, with a short silence while the device locks
  on, plus your **Lock delay**.
- **A lossy song** (MP3, AAC, Ogg Vorbis, Opus...): stays gapless, converted to the rate already
  playing. The label says so.
- **Dolby or DTS passed to a receiver:** starts on its own, with a short gap before and after.
- **DSD passed as DSD or DoP** (see [DSD](#dsd)): gapless into a song at the same DSD rate. A
  song at another DSD rate, or one that isn't DSD, switches the output as a rate change does.

## The label

Next to the switch, Rufin says what reaches the output for the song that's playing:

- **Bit-perfect:** every decoded sample arrives unchanged. A 16-bit song on a 24-bit DAC counts for it,
  and so does DSD that arrives as DSD or as DoP.
- **Exclusive:** Rufin has the output to itself, but the song decodes to floating point, as most
  lossy formats do, and integer hardware can't take that unchanged, though it still gets the exclusive play path.
  DSD that Rufin has to convert reads this way too. A song that decodes to floating point and
  goes past full scale plays just low enough for its peak to fit once Rufin knows the peak, and
  until then what goes over is limited instead of clipped.
- **Altered**, followed by what changed: **Resampled** when the output doesn't take the song's
  rate or you left that rate out, **Mixed** to fewer channels, or **Shortened** to fewer bits.
  Rufin also gives a toast for it once per output and change.

### How far you can trust it

Rufin compares what each song decodes to with what it hands the output, then checks with the
system that the output really runs that way. How deep that check reaches depends on the system:

| System  | How is the output held                                                        | What is read to verify                                              | How much you can trust the **Bit-perfect** label                                                      |
| ------- | ----------------------------------------------------------------------------- | ------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| Linux   | Asks PipeWire or PulseAudio to step aside, then opens the sound card directly | The rate and format the kernel set on the hardware                  | As much as you trust the Linux kernel driver code, by far the highest in this list                    |
| Windows | Exclusive mode                                                                | That the output is Rufin's alone, not what the hardware runs at     | High: Windows' mixer is out of the way, but a driver could still convert without saying anything      |
| macOS   | Hog mode, setting the device's rate and bit depth for each song               | That it's Rufin's alone, and the rate and format the device runs at | High for up to 24 bits: Core Audio takes floating point from apps, which holds 24-bit samples exactly |
| Android | Its own USB audio driver; Android's mixer never sees the audio                | The rate, where the device reports it                               | As high as it goes: Rufin itself fills the packets the device receives                                |

For every system this can't go further than output plug. We have no idea about what the DAC or receiver does inside, its own volume, filters or upsampling.
## Output settings

Under **Preferences → Playback → Audio → Bit-perfect playback**, each output Rufin can hold has:

- **Test tone:** plays the check again, pausing what's playing.
- **Rates:** tap a rate to leave it out, for receivers that fumble some rates or take long to
  switch. A song at a rate left out plays at the nearest higher whole multiple you kept, so
  44.1 kHz becomes 88.2 kHz, or else at the highest rate you kept.
- **Lock delay (ms):** silence before playback, for receivers that miss the first moment while
  they lock on.
- **Full mode** (Android): many USB-C adapters start in a basic mode that only plays 48 kHz.
  Full mode switches them to their full set of rates, such as 44.1 kHz. Some phones then need
  the adapter replugged, and if a phone doesn't allow the switch at all, Rufin says so and stops
  offering it.

## DSD

A held output gets DSF and DSDIFF songs without converting them to PCM, in one of two ways:

- **As DSD,** on Linux, when the sound card offers DSD, which it does for DACs the kernel knows
  to play it. The label shows **Bit-perfect · DSD64**.
- **As DoP,** DSD packed into 24-bit PCM samples that a DAC with DoP support unpacks. No output
  can tell Rufin whether the DAC does, and one that doesn't plays the packing as noise, so you
  turn on **DSD over PCM (DoP)** in the output's settings. It shows when the output takes 24-bit
  PCM at the rate DoP needs: 176.4 kHz for DSD64, 352.8 kHz for DSD128. This is the way on
  Windows, macOS and Android. The label reads **Bit-perfect · DSD64 as DoP**.

Where neither applies, Rufin converts the song to PCM and the label reads **Exclusive** or
**Altered**. An output Rufin shares always gets DSD converted.

## Dolby and DTS

On Linux, a held HDMI output gets AC-3, E-AC-3 and DTS undecoded when the receiver reports it
decodes them. An S/PDIF output can't report anything, so you tick **Dolby Digital** and **DTS**
under **Your receiver decodes**; S/PDIF can't carry Dolby Digital Plus. A DTS-HD track, or an
AC-3 track with E-AC-3 additions, reaches the receiver as its core only, labeled **Core stream
only**. Other systems decode these formats on a held output. See also
[Dolby and DTS passthrough](/docs/playback/output#dolby-and-dts-passthrough) for outputs Rufin
shares.
