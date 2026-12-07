# Web UI & headless

The web UI runs Rufin from a browser on another device. Music keeps playing on the device
running Rufin: the browser is a remote, not a player. It covers most preferences.

Turn it on under **Preferences → Controller**. It listens on port 1717 by default, or the
next free one, and only for this device until you turn on **Allow remote connections**. A
browser stays signed in for a year; regenerating the **Access token** signs out every one.

Rufin serves plain HTTP. To reach it from outside your network, put it behind a reverse
proxy with HTTPS.

## Running headless

Rufin runs without a window on a server or a computer with no screen:

```sh
RUFIN_API_TOKEN=your-token rufin --headless --listen 0.0.0.0:1717
```

`RUFIN_API_TOKEN` takes the place of the access token. Headless Rufin uses the desktop app's
profile on that computer, but not its **Controller** preferences. With Rufin Connect on, it's
one of your devices, so you can cast to it and play its music from the others.
[Command line & API](/docs/integrations/command-line) lists the options and the HTTP API.
