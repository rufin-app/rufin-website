# Casting

Rufin plays on speakers and TVs on your network, and on your other Rufin devices. Rufin
sends the music itself, so the speaker needs no app. Your queue, controls and history
stay in Rufin.

## Pick a device

- **Desktop:** the output button in the bottom bar opens **Casting**. **This device** comes
  first, then the devices Rufin finds on the network, each marked with how it is reached.
  The list updates while it is open
- **Android:** **Output** in Now Playing or the mini player opens **Audio output**. The
  phone's own outputs come first: its speaker, Bluetooth and wired headphones. Network
  devices follow, then your devices under **Rufin Connect**. **Connect a device** opens
  Android's Bluetooth settings

Pick **This device**, or one of the phone's own outputs, to come back. The queue goes on
here from where the speaker stopped.

## Kinds of devices

- **Google Cast:** Chromecast, Google and Nest speakers, and TVs and speakers with Google
  Cast built in
- **UPnP:** DLNA renderers such as AV receivers, network streamers and smart TVs. Rufin
  asks each one which formats it plays
- **Plex Companion:** Plex apps that can play music, listed once you have added a Plex
  server. The Plex app plays the queue from your Plex server, so only songs from that one
  server can be cast to it
- **Rufin Connect:** your paired devices. Casting plays this device's queue there, and this
  device's controls drive it. See [Moving playback](/docs/connect#moving-playback)

## How the music gets there

- **Local, WebDAV and Samba songs:** this device sends them to the speaker over the local
  network, so it has to stay on and on the same network while it casts
- **Server songs:** the speaker gets the song from your server directly, with a link that
  lets it in. Turn on **Proxy casting through Rufin** under **Preferences**, **Privacy**
  to send server songs through this device too, so the speaker never sees the server's
  address or login
- **Formats:** a Google Cast device gets the original file when it is MP3, FLAC, AAC, Ogg,
  Opus, WAV or WebM. A UPnP device gets the original when it says it plays that format,
  and MP3 otherwise. Anything else, Rufin converts first
- **Casting network:** a computer on more than one network, such as Wi-Fi and a VPN, can
  pick the one that reaches the speakers under **Preferences**, **Privacy**, **Casting
  network**. **Automatic** picks it by itself

## While casting

- **Controls:** play, pause, seek, skip and volume work the speaker. The volume is the
  speaker's own. On Android the volume buttons change it too
- **Equalizer:** on Google Cast and UPnP devices, Rufin applies the equalizer and sends
  what comes out as MP3 or FLAC, chosen under **Cast format**. **Apply** restarts the
  stream with the change. The visualizer also makes Rufin send its own stream
- **Not available:** crossfade, playback speed, keeping the pitch, and the audio output.
  They come back on **This device**

## AirPlay

Rufin leaves AirPlay to macOS. On a Mac:

1. Keep **Audio output** at **System default**: under **Preferences**, **Playback**, or in
   the bottom bar's playback settings.
2. Pick the AirPlay speaker or Apple TV in **Control Center**, **Sound**, or under **System
   Settings**, **Sound**, **Output**.

Rufin then plays to it as to any speaker of the Mac, with crossfade, the equalizer and the
rest. A speaker picked while Rufin plays gets the sound once playback stops and starts
again.

## Android's media controls

On Android, pick network devices in Rufin's own **Audio output**. Android's media controls,
in the notification and Quick Settings, only list Cast devices for apps built on Google's
Cast SDK or Android's media transfer. Rufin casts with its own player instead, so
Cast, UPnP and Plex devices are missing there, and casting from the media controls does not
move Rufin.

While Rufin casts, the media controls still play, pause and skip on the speaker, and their
volume slider changes the speaker's volume.
