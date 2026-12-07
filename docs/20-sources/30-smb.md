# SMB

An SMB source reads music from a Windows or Samba share. Rufin reads the files' tags itself
and plays the original files, so **Stream quality** doesn't apply. Favorites, ratings and play
counts stay in Rufin; tag and lyrics edits are written to the files on the share.

## When changes show up

The server tells Rufin when files change, so changes show up within seconds. Rufin also reads
the share again every hour while it's selected, which catches changes the server didn't
report.

The first sync reads every file's tags over the network, which takes a while on a large
library.

## Connection options

**Alternate addresses** are tried in order when the first can't be reached. **Selected
folders** and **Excluded folders** limit what Rufin reads; a relative path starts at the
share's address. **Require SMB encryption** refuses servers that don't encrypt the connection.
