# SMB

Rufin reads the files' tags itself and plays the original files. Favorites, ratings and play
counts stay in Rufin; tag and lyrics edits are written to the files on the share.

## When changes show up

The server tells Rufin when files change, so changes show up within seconds. Rufin also reads
the share again every hour while it's selected. The first sync reads every file's tags over the
network, which takes a while on a large library.

A relative path in **Selected folders** or **Excluded folders** starts at the share's address.
