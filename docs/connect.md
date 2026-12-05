# Rufin Connect

Rufin Connect pairs your own devices. Paired devices share one profile: they keep their
sources, playlists, favorites and listening history in sync, move playback between each
other, and play each other's local music.

## Open Rufin Connect

- **Desktop:** the **Controller** button in the top bar, then **Rufin Connect**. The switch
  turns it on and off, and the button beside it opens it
- **Web UI:** the **Rufin Connect** button in the top bar
- **Android:** **More**, **Rufin Connect**

The first-run setup offers it too.

## Connect a device

On the device that has your library:

1. Open **Rufin Connect** and press **Invite**.
2. The first time, Rufin asks **Where are your devices?**:
   - **On this network only:** the same Wi-Fi or wired network
   - **Anywhere:** through the public relays
   - **Anywhere, through your own relay:** enter its **Relay address**
3. Press **Enable Rufin Connect**.

On the device you want to add:

1. Open **Rufin Connect** and press **Join**.
2. Press **Join** next to the first device under **Nearby devices**. A device on another
   network isn't listed: press **Copy invitation** on the first device, send the code over,
   and paste it under **Device invitation**, **Join profile**.
3. Confirm **Join profile**. The device you add takes the profile of the one you join, so
   its own data is removed first.

Both devices then show the same emoji. Check that they match and press **These emoji
match** on both. The new device receives the profile, with its progress shown, and says
**Connected** when it's done.

**Invite** next to a nearby device does the same from the other end: it asks that device
to join this one.

## What stays in sync

- **Sources:** servers, WebDAV and SMB connections, and their logins
- **Local folders:** a device's local music shows on the others as a source named after it.
  See [Playing another device's music](#playing-another-devices-music)
- **Playlists:** Rufin playlists, smart playlists, playlist folders and playlist pictures
- **Favorites and ratings** kept by Rufin
- **Listening history:** listens and play counts
- **Lyrics** you picked, and [videos you paired](/docs/videos) with tracks
- **Scrobbling accounts**
- **Sidebar pins**
- **Library preferences:** distinct track covers, sort tags, folder albums, split featured
  artists, external metadata, and lyrics you stopped from loading automatically
- **Analysis:** loudness, waveforms and fingerprints, so another device doesn't work them out
  again
- **The relay** devices find each other through

Changes travel as soon as the devices reach each other, through any device that is online.

## What stays on each device

- **The queue:** each device plays its own. Another device can still continue it, see
  [Moving playback](#moving-playback)
- **Downloads**
- **Where local music lives:** a local source's folders belong to its device
- **Writing ratings into files**
- **Every other preference:** appearance, playback, audio and the rest
- **The device name**, under **Device name**

## Moving playback

- **Continue from:** when another device played more recently and this one isn't playing,
  Rufin offers **Continue from** that device. It takes over that device's queue where it
  stopped. A device that is online pauses and hands its playback over; one that is away is
  continued from where it last told the others
- **Casting:** paired devices are listed under **Casting** in the output button, marked
  **Rufin Connect**. Casting plays this device's queue on that device, and this device's
  controls follow and drive it. Leaving it continues that device's queue here. See
  [Casting](/docs/casting) for speakers and TVs
- **Play and pause:** the buttons next to a device under **Connected devices** play and pause
  it

## Playing another device's music

A device's local music folders show on the other devices as a source named after that
device, which you can rename. It reads like a server: browse and play it, or download from
it. The device that has the files has to be online and running Rufin. It sends the original
file, or transcodes it when the listening device's audio quality asks for a smaller format.

## Sync folder

Paired devices sync directly whenever they reach each other. A sync folder carries the same
changes between devices that are never online at the same time, such as a laptop and a
phone that each run Rufin only now and then. Each device leaves its changes in the folder,
and the others pick them up whenever they run next.

The devices have to be paired first, with both online once. A sync folder can't pair devices.

The folder can be:

- **On the device:** a folder that another program keeps the same on every device, such as
  [Syncthing](https://syncthing.net/)
- **On a server:** a folder on a saved **WebDAV / Nextcloud** or **SMB / Samba** connection,
  which every device reaches by itself

Each device has its own setting. Set it on every device that should use the folder, each
pointing at its own copy or at the same folder on the server.

### Syncing with Syncthing

1. Pair the devices with Rufin Connect.
2. In Syncthing, share one folder between the devices, for instance `~/Sync/Rufin` on a
   computer and a folder in the phone's storage.
3. On each device, open **Rufin Connect** and go to **Sync folder**:
   - **Desktop and Web UI:** set **Storage** to **This device**, and pick or type that
     device's copy under **Folder**
   - **Android:** pick **This device**, then **Choose folder** and the folder Syncthing syncs
4. Rufin makes a `Rufin Connect` folder inside it. Leave what's in there to Rufin.

You can share a folder that holds other files too, but a folder of its own keeps things
simple.

### How it behaves

- **No conflicts:** each device writes only inside its own folder,
  `Rufin Connect/<profile>/<device>/`, and only reads the others'. No file is ever changed
  by two devices, so Syncthing has nothing to resolve
- **Files:** changes go into `.rcs` files, each named after the range of changes it holds.
  A device writes a new file after each change, and once it has more than 64, merges them
  into one and deletes the rest
- **Encrypted:** the files are encrypted with the profile's key, so Syncthing, the server
  or anyone with the folder sees only encrypted files in folders named by random ids. Only
  the profile's devices can read them
- **Half-synced files are fine:** a file that hasn't fully arrived yet doesn't decrypt, and
  Rufin reads it again later. When files arrive out of order, Rufin waits for the earlier
  ones first
- **When Rufin reads:** when Rufin Connect starts, every 5 minutes, when you press
  **Refresh**, and when you set the folder. A folder on the computer is also watched, so
  Rufin reads it a couple of seconds after Syncthing changes it. A folder picked on Android
  isn't watched
- **Leaving:** a device that disconnects leaves a note in the folder, so the others learn it
  even when they never meet it again

Don't delete files in `Rufin Connect`. Each device writes a change only once, so a deleted
file is gone for every device that hadn't read it yet. To stop using the folder on a
device, press **Clear**.

## Managing devices

**Connected devices** lists the profile's devices: online ones are marked, and each says
whether it is reached **Direct** or **Via relay**.

- **Test connection:** checks that the device answers
- **Remove device:** takes its access away. The removed device leaves the profile, and can
  only come back by pairing again
- **Disconnect this device:** leaves the profile. The library on this device stays
- **Turning Rufin Connect off** does the same

## How devices connect

Rufin Connect needs no account and no server. Connections between devices are end-to-end
encrypted ([Iroh](https://www.iroh.computer/)) and go directly where possible. A relay
helps devices find each other. Pick it under **Preferences**, **Integrations**, **Iroh
relay**, or **Change** next to it in Rufin Connect: off, the public relays, or a relay of
your own. [Rooms](/docs/rooms) use the same relay, and it syncs to the profile's devices.

- **Relay off:** devices reach each other on the same network only
- **Relay on:** devices reach each other from anywhere
- **Nearby discovery:** lists Rufin devices on the same network to join or invite. It can be
  turned off after pairing

## Privacy

- **Pairing:** the emoji prove both devices see the same connection, so no one in between can
  join. Approving gives the new device your profile and saved logins
- **Logins:** they leave a device only encrypted with the profile's key, and stay in each
  device's system keyring, which Rufin Connect needs to start
- **The sync folder:** holds only encrypted files
- **Relays:** a relay sees which devices connect and from where, not what they say to each
  other
