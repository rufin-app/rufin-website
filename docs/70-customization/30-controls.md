# Controls

Keys, clicks and, on Android, taps and swipes are set under **Preferences → Controls**. They're
saved on each device and don't sync through [Rufin Connect](/docs/devices/connect). The
[web UI](/docs/devices/web-ui) uses and changes the keys of the Rufin it controls, read for the
browser's platform, so a Mac browser gets the macOS keys.

## Keys

Click a shortcut and press the new keys. Escape stops listening, and Backspace takes the key
away. A key another action had moves to the new one, and Rufin says which it came from. Each
group's **Reset** puts its keys back.

Keys without Ctrl, Cmd or Alt, such as Space, work only when you aren't typing in a field. The
browser keeps the keys it uses itself, such as Ctrl+W.

On Android the keys work with a hardware keyboard, and Meta+/ lists them. Android lists only
actions it has a part for, and the side panels' keys only where the window shows the panels.
Volume, media keys and Back stay with Android.

## Global shortcuts

Global shortcuts work while Rufin isn't focused. They're for playback, and none is set until
you choose one.

- **Wayland:** your desktop owns them. **Set Up** asks it, and it asks you which keys to use;
  **Change** opens its own dialog when it has one. The group is missing when the desktop has no
  global shortcuts. The desktop finds Rufin by its app ID, so a build run from its source
  folder without its desktop entry installed can't set them up.
- **X11, Windows and macOS:** Rufin takes the keys you set. A key another app already holds
  doesn't reach Rufin.

Android has no global shortcuts. For other actions, bind
[commands](/docs/integrations/automation#commands) in your desktop's shortcut settings.

## Clicks

**Double-click a track** (**Tap a track** on Android) sets what playing a track from a list
does. **Middle-click an item** plays any album, artist, playlist, genre, folder, Quick Mix or
track whose menu offers Play, and leaves the page as it is. Stations and saved filters ignore
it. In the web UI a middle-click Rufin doesn't use opens the link in a new tab as usual.

On Android, what swiping a row does is in the same group, **Rows**.
