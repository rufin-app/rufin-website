# Local folders

All your music folders form one source, **Local**. Rufin reads the files' tags itself, keeps
favorites, ratings and play counts, and writes tag, lyrics and playlist edits back to the
files. The [files Rufin reads](/docs/sources#files-rufin-reads) are the same for WebDAV and SMB.
In the web UI, folders are paths on the computer running Rufin.

## When changes show up

On desktop, Rufin watches the folders, so added, changed and removed files show up within
seconds, and it checks everything again every hour while Local is the selected source.
On Android, a change shows up when Android reports it, and at the hourly check.

- **Mounted network folders:** an NFS, SMB or sshfs mount only reports changes made from this
  computer. Changes made elsewhere show up at the hourly check. Add the share as an
  [SMB](/docs/sources/smb) source to see them sooner.
- **Many folders on Linux:** watching takes one inotify watch per folder. When the system
  limit is reached, the folders left over show **Changes Found Hourly** under **Preferences →
  Library → Local**, and their changes show up at the hourly check. Raise the limit, for example with
  `sudo sysctl fs.inotify.max_user_watches=524288`, and keep it in `/etc/sysctl.d/`.
- **Unplugged drives:** a folder that's gone keeps its tracks, and on desktop shows
  **Unavailable** under **Preferences → Library → Local**. **Locate Folder** points Rufin to
  where it is now.

[Resync Library](/docs/sources#keeping-up-with-changes) reads everything again.

## Flatpak

The Flatpak sees only the folders you choose. With xdg-desktop-portal older than 1.21.2, as
on Debian 13, a chosen folder can become unavailable after a reboot
([#1605](https://github.com/rufin-app/rufin/issues/1605)). Give Rufin the folder directly
instead, in Flatseal or with:

```sh
flatpak override --user --filesystem=xdg-music app.rufin.rufin
```

Use the folder's path in place of `xdg-music` if your music is elsewhere, then add the folder
again in Rufin.

## Excluded folders

**Excluded folders**, under **Preferences → Library → Local**, leaves a folder and everything
in it out. A relative path starts at each music folder. Android has excluded folders for
WebDAV and SMB only.

Deleting a track deletes its file only with **Allow permanently deleting tracks** on, under
**Preferences → Advanced**.
