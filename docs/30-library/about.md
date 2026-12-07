# Library

The library shows one source at a time, but Playlists, Smart Playlists and Radio cover every
source. **Search** and **Moods** are hidden from the sidebar by default; **Preferences →
Customization → Layout → Sidebar items** shows them. Moods needs Mood tags and isn't
supported for Jellyfin. An artist's **Appears On** holds albums where the artist is only a
track artist.

## Search

Rufin ignores case and accents, and every word you type has to appear, in any order. Tracks
match on title, artists, album, album artists, comment, year, genre and mood. There are no
field names, quotes or operators.

While a server is out of reach, search finds only tracks you can play offline.

**By Lyrics** searches the lyrics of every source. Words in double quotes stay together as a
phrase. It finds only lyrics already downloaded; to search all of a server's, set
**Preferences → Storage → Lyrics** to **Download Automatically**.

In **Filter**, **Lossless** is FLAC, ALAC, WAV, AIFF, APE, WavPack, TTA, DSD or any track that
reports a bit depth, and **Hi-res** is lossless above 16 bits or 48 kHz. **Videos** includes
tracks with a paired video. Unrated items never match a **Rating** filter.

## How files are grouped

Rufin reads the tags of Local, WebDAV and Samba files itself. Servers keep their own grouping.

- **Several artists:** `ARTISTS` and `ALBUMARTISTS` win over `ARTIST` and `ALBUMARTIST`.
  Values split at `;` and at ` / ` with spaces around it, so AC/DC stays one name.
- **Featured artists:** with **Split featured artists** on, the default, `ARTIST` also splits
  at `feat.`, `feat`, `ft.` and `ft`.
- **No album artist:** a compilation goes to Various Artists, any other album to its first
  track artist.
- **Albums:** tracks with the same MusicBrainz album ID form one album. Otherwise an album is
  its album artists, title, `ALBUMVERSION`, year and reissue year. With **Group albums by
  folder** on, an album is its title and folder, and disc folders such as `CD1` join their
  parent.
- **Compilations:** `COMPILATION` is `1` or the release type says `compilation`.
- **Release type:** `RELEASETYPE` sorts albums on the artist page. When it's missing, Rufin
  asks MusicBrainz, if external lookups are allowed.
- **Genres and moods:** split at `;`, ` / ` and `,`. A track without a genre counts under its
  album's.
- **Sorting:** names sort without a leading article such as "The". **Use sort tags** sorts by
  `ARTISTSORT`, `ALBUMARTISTSORT`, `ALBUMSORT` and `TITLESORT` instead.

**Split featured artists**, **Group albums by folder** and **Use sort tags** are under
**Preferences → Advanced → Library**.

## Favorites and ratings

Jellyfin, Emby and OpenSubsonic servers store favorites; Rufin keeps the rest.

Jellyfin and Plex store ratings, half stars included. OpenSubsonic stores whole stars, and
Local sources keep whole stars too. With **Enable partial star ratings**, under
**Preferences → Advanced → Ratings**, both keep half stars, and OpenSubsonic gets the rating
rounded up. Rufin keeps Emby, WebDAV and Samba ratings itself.

**Write ratings to files**, in the same place, for Local, WebDAV and Samba, writes track ratings as
`FMPS_RATING` in every tag format and also as `POPM` in ID3v2. Scans read those and the
`RATING` tags other players write, as stars out of five, points out of ten or a percentage.
