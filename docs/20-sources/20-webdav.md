# WebDAV

A WebDAV source reads music from a folder on a WebDAV server, such as a NAS, rclone or Apache.
Rufin reads the files' tags itself and plays the original files, so **Stream quality** doesn't
apply. Favorites, ratings and play counts stay in Rufin; tag and lyrics edits are written to
the files on the server. For Nextcloud and ownCloud, see [Nextcloud](/docs/sources/nextcloud).

## When changes show up

Rufin reads the whole folder again about once an hour while the source is selected, so new
files can take up to an hour to appear. **Resync Library** reads it now.

The first sync reads every file's tags over the network, which takes a while on a large
library.

## Connection options

**Alternate addresses** are tried in order when the first can't be reached, such as a local
and a public address. **Custom HTTP headers** pass a reverse proxy's authentication, and
**Certificate authority (PEM)** trusts a self-signed certificate. **Selected folders** and
**Excluded folders** limit what Rufin reads; a relative path starts at the source's address.
