# Troubleshooting

## Logs

**Logs** is in the main menu, and under **Settings** on Android. 

Rufin also saves its log here:

| System | Log folder |
| --- | --- |
| Linux | `~/.local/state/rufin/logs` |
| Flatpak | `~/.var/app/app.rufin.rufin/.local/state/rufin/logs` |
| macOS | `~/Library/Caches/app.rufin.rufin/logs` |
| Windows | `%LOCALAPPDATA%\Rufin\cache\logs` |

### Debug logging

You can enable debug logging from the troubleshooting menu inside the app, and that setting is saved. To do it from the terminal (i.e. if Rufin doesn't even start), set `RUST_LOG=debug` to turn on debug logging from the start and see the log in the terminal:

```sh
flatpak run --env=RUST_LOG=debug app.rufin.rufin              # Flatpak
RUST_LOG=debug rufin                                          # other Linux packages
RUST_LOG=debug /Applications/Rufin.app/Contents/MacOS/rufin   # macOS
$env:RUST_LOG = "debug"; rufin                                # Windows PowerShell
```

## Backups

A `.rufin-backup` file holds your settings, sources and what you've made in Rufin, but not
your music, downloads or caches. You can encrypt the backup with a password. Backups are under **Preferences → Backups**.

Restored on another install or device, the playlists, favorites and play counts of local files
find their files again when those are in the same folders. Restoring **Settings and sources**
replaces the sources set up before it. On Android, a backup made before 0.22.0 will not work for playlist files (.m3u and so on); so you need to add these manually.

### Automatic backups

Automatic backups run only while Rufin is open, or soon after it next starts. Rufin keeps the 2
newest by default and leaves exported backups alone. 

Choose a **Backup Folder** outside Rufin's data folder to keep backups through a reset or an
uninstall. On Android, the default folder is removed with the app.

## Start over

At the bottom of **Preferences → Storage**, both resets restart Rufin and delete downloads and
backups in Rufin's own folders. **Clear all cache** keeps your sources and saved logins, and
removes your settings, playlists, favorites and history. **Clear all data** removes everything, including the keyring passwords.

## Uninstall

Remove Rufin the way you installed it. On Android, uninstalling removes all of Rufin's data; for flatpaks, everything is under the same `app` folder.  On other
desktops, delete these folders to remove your settings and library:

| System  | Folders                                                                             |
| ------- | ----------------------------------------------------------------------------------- |
| Linux   | `~/.config/rufin`, `~/.local/share/rufin`, `~/.cache/rufin`, `~/.local/state/rufin` |
| macOS   | `~/Library/Application Support/app.rufin.rufin`, `~/Library/Caches/app.rufin.rufin` |
| Windows | `%APPDATA%\Rufin`, `%LOCALAPPDATA%\Rufin`                                           |

## Get help

Ask in the [Matrix room](https://matrix.to/#/#rufin:rufin.app) or in
[GitHub Discussions](https://github.com/rufin-app/rufin/discussions). Report bugs as
[GitHub issues](https://github.com/rufin-app/rufin/issues), with a log made with **Debug
logging** on.
