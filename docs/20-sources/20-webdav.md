# WebDAV

Rufin reads the files' tags itself and plays the original files. Favorites, ratings and play
counts stay in Rufin; tag and lyrics edits are written to the files on the server. For
Nextcloud and ownCloud, see [Nextcloud](/docs/sources/nextcloud).

## When changes show up

Rufin reads the whole folder again about once an hour while the source is selected. The first
sync reads every file's tags over the network, which takes a while on a large library.

A relative path in **Selected folders** or **Excluded folders** starts at the source's address.
