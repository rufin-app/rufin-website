# Local folders

All your music folders form one source, **Local**. Rufin keeps its favorites, ratings and play
counts, and writes tag, lyrics and playlist edits to the files. It reads the same
[files](/docs/sources#files-rufin-reads) as WebDAV and SMB.

## When changes show up

On desktop, Rufin watches the folders, so added, changed and removed files show up within
seconds, and it checks everything again every hour while Local is the selected source.
On Android, a change shows up when Android reports it, and at the hourly check.

- **Mounted network folders:** an NFS, SMB or sshfs mount only reports changes made from this
  computer. Changes made elsewhere show up at the hourly check. 
- **Many folders on Linux:** watching takes one inotify watch per folder. When the system
  limit is reached, the folders left over show **Changes Found Hourly** under **Preferences →
  Library → Local**, and their changes show up at the hourly check. Raise the limit with
  `sudo sysctl fs.inotify.max_user_watches=524288`, and keep it in `/etc/sysctl.d/`.
- **Unplugged drives:** a folder that's gone keeps its tracks. Another case this can occur is for sandboxed packages like Flatpak and Android. **Locate Folder**, under
  **Preferences → Library → Local**, tries to resolve the folder again. On Android, an ejected
  SD card's folder comes back by itself when the card does. In either case, there is a 60-days grace period until Rufin accepts that tracks are gone. 
- **Folders with the same name:** the Folders page shows where each one is, such as
  **SD card/Music**, instead of its name.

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

## Excluded folders and deleting

A relative path in **Excluded folders** starts at each music folder. On Android, you choose
the folder to exclude instead of typing its path.

Deleting a track deletes its file only with **Allow permanently deleting tracks** on, under
**Preferences → Advanced**.
