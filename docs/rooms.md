# Rooms

Listen to the same music together with friends, each on your own device.

## Start a room

1. Open **Rooms**: the people button in the top bar, or on Home's bar on Android.
2. Enter the name the others will see. **Choose avatar** next to it picks a picture, or
   keeps your initials.
3. Press **Create a room**, then **Copy invite** and send it to the people you want to
   listen with.

The room starts with the queue you already have. When you end the room, everyone gets
their own queue back.

## Join a room

Open the invite link. Rufin opens and asks whether to join. You can also paste the link
under **Rooms**, **Join a room**.

## Listening together

- **Your own copy:** each listener plays the song from whichever source they have it in. Rufin finds it by the same item on a server you both use, the same MusicBrainz recording, the same audio, or the same title and artist at the same length
- **Sitting out:** a song you don't have plays without you until the room moves on. The room shows who sits it out, and skips a song nobody can play
- **Modes:** shuffle and repeat belong to the room, Auto DJ to the host. Volume, output and equalizer stay your own
- **Dropped connection:** Rufin finds its way back into the room by itself for a minute
- **Size:** up to 16 listeners

## Who controls playback

The host controls playback. Everyone else can:

- **Add songs:** up to 50 at once, at the end of the queue. Adding more, or playing something right away, sends the host a request to allow or decline
- **Change their own songs:** remove or move the songs they added
- **Vote to skip:** a song is skipped once more than half of the listeners who have it vote
- **Pause:** pausing stops only their own device

Turn on **Members can control playback** to let everyone play, pause, seek, skip, add,
remove and reorder songs as the host does.

## Chat

**Chat** sits next to **Queue**. Besides what people say, it shows what happens in the
room: who joins, leaves or becomes host, what changes in the queue, and songs skipped by
vote. Links open in the browser, and a message of only a few emoji shows large. Messages
travel encrypted, like everything else in the room, and pass through the host's device on
their way to the others. Chat is not saved; it lasts as long as the room.

## Running a room

Open a listener's menu in **Rooms**:

- **Make host:** hands them the room, its queue and its settings
- **Remove from room:** disconnects them. They can't come back with the invite while the room lasts

**New invite link** next to the invite moves the room to a new link. The old one stops
letting anyone in, and the listeners already in the room move along. Use it when the
invite has reached people it shouldn't have.

**End room** stops listening together for everyone. To leave without ending it, pick
**Make … host and leave** there instead.

### Keep the link

**Keep room link persistent** keeps the same invite working: **Create a room** opens the
room at that link again, so the link can be shared once and stays good. Removed listeners
stay removed. If you handed the room to someone who still hosts it, creating the room
joins theirs instead. Turn it off, or make a new invite link, to retire the link. It
needs a relay, so it isn't available for rooms on your network only.

**Open room when Rufin starts** opens the kept room by itself each time Rufin starts, so
the link works whenever Rufin is open.

## Avatars

Avatars come with Rufin, so a room sends only an avatar's name, never a picture. If a
listener picks one your Rufin doesn't have yet, you see their initials. The sets and who
made them are listed under **About Rufin**, **Credits**.

New avatars, a single one or a whole set in any style, are welcome as contributions:
see `resources/avatars/README.md` in the
[Rufin repository](https://github.com/rufin-app/rufin). Their licence has to let anyone
share them.

## How devices connect

Rooms need no account and no server. Connections between devices are end-to-end
encrypted ([Iroh](https://www.iroh.computer/)) and go directly where possible. A relay
helps devices find each other. The host picks it under **Preferences**, **Integrations**,
**Iroh relay**: off, the public relays, or a relay of their own. Guests set up nothing;
the invite names the relay.

- **Relay off:** the room is reachable on the host's network only, and no relay is involved
- **Relay on:** guests reach the host through the relay first, also on the same network, so joining needs the internet

## Privacy

- **The invite link:** the room's details stand after the `#`, a part of the address that browsers never send, so rufin.app does not learn them
- **One identity per room:** an invite stops working when its room ends, unless the link is kept. Your Rufin shows each room an identity of that room alone, so two rooms can't tell they had the same listener
- **What the others see:** your name and avatar, what you say in chat, and which of the room's songs you can play
- **Network address:** your device connects to the host's, so the host's device learns your network address
- **No music:** a room carries only its queue, chat and where it is in a song, never audio
- **Relays:** a relay sees which devices connect and from where, not what they say to each other
