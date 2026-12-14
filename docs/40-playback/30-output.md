# Output & casting

These settings are under **Preferences → Playback → Audio** unless noted.

## What reaches the output

On desktop, each song plays at its own sample rate and channel count when the output accepts
them. Android plays mono up to 7.1 in the standard layouts and mixes others down to stereo.
The system's mixer applies, and on Android it resamples; for untouched samples, turn on
[Bit-perfect playback](/docs/playback/bit-perfect).

### A device you picked

With **Audio output** at **System default**, Rufin plays where the system sends sound and moves
with it. A device you pick keeps Rufin's sound: when it's unplugged or switched off, playback
stops and carries on once the device is back, and on Linux the system's sound settings can't
move Rufin to another device. To play elsewhere, change **Audio output**.

### AirPlay on a Mac

Rufin delagates AirPlay to MacOS and doesn't implement anything itself. Keep **Audio output** at **System default**, then pick the AirPlay speaker in Control Center
or Sound settings. 

### Dolby and DTS passthrough

AC-3, E-AC-3 and DTS tracks go to your receiver undecoded when the output accepts them and
nothing would change the sound: volume at 100%, speed 1×, the equalizer and effects off for
this output, and loudness normalization leaving the level alone. A track passed through
doesn't crossfade. On Android this takes Android 10 or later and an output that takes the
format, such as HDMI to a receiver. For outputs Rufin holds, see
[Bit-perfect playback](/docs/playback/bit-perfect#dolby-and-dts).

## Casting

Rufin casts to Google Cast and UPnP (DLNA) devices, to Plex apps once you've added a Plex
server, and to your [Rufin Connect](/docs/devices/connect) devices. A queue cast to Plex can
only hold songs from one Plex server and profile.

Because Rufin implements casting protocols in Rust instead of using Google's SDK, Android's own output switcher doesn't list Rufin's network devices: pick them in output selector inside the app. While casting, the notification and the volume buttons control the
speaker.

Local, WebDAV and SMB songs play from this device, so it has to stay on. Server songs go
from your server to the speaker, unless **Proxy casting through Rufin**, under **Preferences →
Privacy & Security**, is on: then the speaker never sees the server's address or login.
**Casting network**, in the same place, picks the network to cast on, such as Wi-Fi rather
than a VPN.

### Formats

Google Cast devices play MP3, FLAC, AAC, Ogg Vorbis, Opus, WAV and WebM as they are, and UPnP
devices the formats they report. Other formats, CUE sheet tracks, and songs played with the
equalizer, effects or visualizer on arrive as MP3, or as 24-bit FLAC when that's picked next
to **Apply** in the equalizer.

### While casting

Crossfade, speed, pitch, loudness normalization and **Audio output** are off until you're
back on **This device**. For the equalizer, see [Sound](/docs/playback/sound#while-casting).


