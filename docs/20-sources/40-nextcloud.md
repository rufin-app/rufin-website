# Nextcloud

Rufin reaches Nextcloud and ownCloud two ways: through the
[Music app](https://apps.nextcloud.com/apps/music) as a Subsonic server, or through WebDAV.

## Through the Music app 

The Music app serves your library over the Subsonic API. Rufin then gets favorites, ratings and
play counts saved on the server, the server's artwork, and a cheaper sync. The disadvantage is, you would not get metadata editing.

Add an **OpenSubsonic** source with the address the Music app's settings show, such as
`https://cloud.example.org/index.php/apps/music/subsonic`. Turn on **Use API key** (**API key**
on Android and in the web UI) and paste a key generated there; the Music app accepts neither
your Nextcloud password nor Rufin's default sign-in.

The Music app finds new files when you open it in the browser and confirm the scan, or with its
`occ music:scan` command. Added and removed tracks then show up in Rufin within 5 minutes;
changed tags within a day, or at once with **Resync Library**. See
[Subsonic & Navidrome](/docs/sources/subsonic) for the rest.

## Through WebDAV

**Sign in with Nextcloud** creates an app password, listed in Nextcloud under **Settings →
Security**.

Changes show up within 5 minutes, and Rufin reads everything again every hour. Files Nextcloud
doesn't know about yet, such as ones copied onto its disk directly, show up only after
Nextcloud scans them (`occ files:scan`). Everything else works as on
[WebDAV](/docs/sources/webdav).
