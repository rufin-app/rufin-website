# Themes

Like other libadwaita apps, Rufin draws its own widgets instead of using the GTK theme your
desktop picks. In **Preferences → Theme**, the **System** theme follows your light or dark
preference and high contrast, and an accent left on **System** follows your accent color.

A GTK 4 theme forced with `GTK_THEME` styles the standard widgets under Rufin's colors. The
Flatpak finds only themes inside its sandbox. Rufin also reads `gtk-4.0/gtk.css` from
`~/.config`, or `~/.var/app/app.rufin.rufin/config` in the Flatpak. Colors it sets give way to a
theme or accent you pick.

## Your own themes

A theme is a JSON file in Rufin's themes folder:

| System | Folder |
| --- | --- |
| Linux | `~/.config/rufin/themes` |
| Flatpak | `~/.var/app/app.rufin.rufin/config/rufin/themes` |
| macOS | `~/Library/Application Support/app.rufin.rufin/themes` |
| Windows | `%APPDATA%\Rufin\config\themes` |

**Open custom themes folder** adds a sample `custom.json` if the folder is empty. Rufin reads
changes only on **Reload themes**. A file with invalid JSON or colors is skipped, and the error
shows below the tiles. On Android, **Import theme** in the top bar copies a file into the app.

```json
{
  "name": "Custom",
  "mode": "dark",
  "colors": {
    "window-bg-color": "#0f172a",
    "window-fg-color": "#e2e8f0",
    "sidebar-bg-color": "#1e293b",
    "shell-frame-bg-color": "#1e293b",
    "shell-panes-bg-color": "#0f172a"
  },
  "accents": [
    { "name": "Sky", "color": "#7dd3fc", "foreground": "#0f172a" },
    { "name": "Rose", "color": "#fda4af", "foreground": "#0f172a" }
  ]
}
```

- **`mode`:** `light` or `dark`. Colors you leave out come from the built-in Light or Dark
  theme.
- **`colors`:** libadwaita color names without the leading `--`, in any CSS color GTK reads.
  `shell-frame-bg-color` colors the top bar, bottom bar and gaps, and `shell-panes-bg-color`
  the panes. Android uses the window, view and error colors, the card, dialog and popover
  backgrounds, and `sidebar-border-color`.
- **`accents`:** optional. `color` is for buttons and highlights, `foreground` for text on
  them. The first is the default.

The file name identifies the theme, so renaming it loses your selection. To add a theme with
Rufin, add it to `resources/themes` in a pull request. See [Contributing](/docs/contributing).
