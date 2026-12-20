# Plugins

Plugins add extended functionality to Rufin. These may be an integration with an unstable service, or simply something that Rufin doesn't want to maintain itself. 

## What a plugin can reach

A plugin runs in a sandbox and reaches only what it declares: the sites it names, and your
library, listening history, playlists, favorites or playback when it asks for them. Its page
lists all of it, and so does the window that installs it. An update that asks for more waits
until you accept it; one that asks for nothing more is taken by itself while
**Update automatically** is on.

It can't run programs. It reads and writes files only in a folder or file you pick for it in
its settings.

## Allowing plugins

Nothing is downloaded or run until you allow plugins, on each device. Before that, the Plugins
page still lists what the sources offer, and switching one on asks first.

## Where plugins come from

**Rufin's plugin repository** is listed by itself. Being in it only means the plugin passed its
checks and a maintainer merged it; they are not maintained by the team. A source you add is a catalog's address or a
folder on this device, and its plugins carry its name beside theirs. One plugin of a name can
be installed at a time.

A plugin its source no longer lists keeps working and gets no update. One
written for a newer Rufin is listed but can't be installed until Rufin is updated.

Private mode stops the sources from being read.

## Sync and removal

Installed plugins, their switches, the sources and what you set in a plugin's settings go to
[paired devices](/docs/devices/connect), sign-ins included, sealed as Connect seals everything.
What a plugin keeps for itself stays on the device.

Installed plugins are kept in Rufin's data folder, beside its downloads. Removing a plugin
deletes its settings, its sign-in and what it kept.

## Writing a plugin

A plugin is a folder with a `plugin.toml` and a `main.luau`. Add that folder as a source to try
it; Rufin reloads it whenever its files change.
[`plugin-examples`](https://github.com/rufin-app/rufin/tree/master/plugin-examples) holds plugins
that use every part of the plugin API, with every `plugin.toml` key explained, to start from.
[`rufin.d.luau`](https://github.com/rufin-app/rufin/blob/master/rufin.d.luau) gives your editor
every call a script can make.

To list it in Rufin's plugin repository, commit and push it, then either open the PR manually, or **Submit** on its page inside the app (it also runs checks).
It opens the repository with your plugin's entry written, for the commit its folder has
checked out.
