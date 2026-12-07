# Troubleshooting

## Logs

**Logs** is in the main menu, and under **Settings** on Android. The web UI has no log: open it
on the device running Rufin. After a crash, the report is at the top of the log the next time
Rufin starts.

Passwords, tokens and cookies show as `<redacted>`, server addresses as `<server>`, and folder
paths keep only their last part. Look over a log before you share it anyway.

Rufin also saves its log here:

| System | Log folder |
| --- | --- |
| Linux | `~/.local/state/rufin/logs` |
| Flatpak | `~/.var/app/app.rufin.rufin/.local/state/rufin/logs` |
| macOS | `~/Library/Caches/app.rufin.rufin/logs` |
| Windows | `%LOCALAPPDATA%\Rufin\cache\logs` |

## Backups

A `.rufin-backup` file holds your settings, sources and what you've made in Rufin, but not
your music, downloads or caches. It is protected by a password unless you choose not to.
Backups are under **Preferences → Backups**, not in the web UI.

Each part you restore replaces what you have. Restoring **Settings and sources** removes
sources the backup lacks, and you may need to choose your local folders again afterwards.

### Automatic backups

Automatic backups run only while Rufin is open, or soon after it next starts. Rufin keeps the 2
newest by default and leaves exported backups alone. With **Encrypt backups**, Rufin saves the
password so scheduled backups don't ask.

Choose a **Backup Folder** outside Rufin's data folder to keep backups through a reset or an
uninstall. On Android, the default folder is removed with the app.

## Start over

At the bottom of **Preferences → Storage**, both resets restart Rufin and delete downloads and
backups in Rufin's own folders. **Clear all cache** keeps your sources and saved logins, and
removes your settings, playlists, favorites and history. **Clear all data** removes everything.

## Uninstall

Remove Rufin the way you installed it. `flatpak uninstall --delete-data app.rufin.rufin` also
removes the Flatpak's data. On Android, uninstalling removes all of Rufin's data. On other
desktops, delete these folders to remove your settings and library:

| System | Folders |
| --- | --- |
| Linux | `~/.config/rufin`, `~/.local/share/rufin`, `~/.cache/rufin`, `~/.local/state/rufin` |
| macOS | `~/Library/Application Support/app.rufin.rufin`, `~/Library/Caches/app.rufin.rufin` |
| Windows | `%APPDATA%\Rufin`, `%LOCALAPPDATA%\Rufin` |

With **Secret storage** set to **System keyring**, under **Preferences → Advanced**, your logins
stay in the keyring. Run **Clear all data** before uninstalling to remove them.

## Get help

Ask in the [Matrix room](https://matrix.to/#/#rufin:rufin.app) or in
[GitHub Discussions](https://github.com/rufin-app/rufin/discussions). Report bugs as
[GitHub issues](https://github.com/rufin-app/rufin/issues), with a log made with **Debug
logging** on.
