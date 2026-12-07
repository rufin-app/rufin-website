# Build from source

```bash
git clone https://github.com/rufin-app/rufin.git
cd rufin
```

A local build shows as **Rufin (Development)** and keeps its own settings and library, apart
from an installed Rufin.

## Linux development container

With Docker or Podman, the container keeps the build dependencies off your system. It builds
the Linux app, Flatpak and packages, but can't start Rufin (unless you are on Fedora with the dependencies, or just use the flatpak).

```just container setup``` sets up the container and make all the `just` commands route through the container, so you can run `just build` or `just build flatpak`. `just container disable` removes this routing. Nix users can use `nix develop` and get the Cachix build cache from `master`.

## Native build

Rufin needs Rust 1.96, CMake 3.25, Ninja, pkg-config, GTK 4.20, libadwaita 1.9 and
GStreamer 1.26 or newer, and `just`.

**Arch Linux:**

```bash
sudo pacman -S --needed \
  base-devel rust cargo cmake ninja just pkgconf gettext gtk4 libadwaita \
  gstreamer gst-plugins-base gst-plugins-good gst-plugins-bad \
  gst-plugins-ugly gst-libav
```

**Debian:** Forky or newer; Trixie's GTK is too old.

```bash
sudo apt install --no-install-recommends \
    rustc cargo cmake ninja-build pkgconf just gettext \
    libglib2.0-dev libgtk-4-dev libadwaita-1-dev gstreamer1.0-tools \
    gstreamer1.0-plugins-bad libgstreamer1.0-dev \
    libgstreamer-plugins-base1.0-dev libgstreamer-plugins-bad1.0-dev
```

**Fedora:**

```bash
sudo dnf install \
  rust cargo cmake ninja-build just pkgconf-pkg-config gettext gtk4-devel \
  libadwaita-devel gstreamer1-devel gstreamer1-plugins-base-devel \
  gstreamer1-plugins-base gstreamer1-plugins-good \
  gstreamer1-plugins-bad-free gstreamer1-plugins-bad-free-extras \
  gstreamer1-plugins-ugly-free gstreamer1-plugin-libav
```

**Windows:** in the MSYS2 UCRT64 terminal:

```bash
ucrt=mingw-w64-ucrt-x86_64
pacman -S --needed base-devel git \
  "$ucrt"-{adwaita-icon-theme,cmake,gdk-pixbuf2,gettext-runtime,gettext-tools} \
  "$ucrt"-{gst-libav,gst-plugins-bad,gst-plugins-base,gst-plugins-good} \
  "$ucrt"-{gst-plugins-ugly,gstreamer,gtk4,hicolor-icon-theme,libadwaita} \
  "$ucrt"-{just,ninja,nsis,perl,pkgconf,rust,shared-mime-info,toolchain,wavpack}
```

**macOS:**

```bash
brew install \
  rust cmake just pkgconf gettext gtk4 libadwaita gstreamer chromaprint \
  librsvg game-music-emu libnice-gstreamer libopenmpt libsoup meson ninja openssl@3 wavpack
```

Then build and run:

```bash
just build
just debug
```

On Windows, `just build` also makes an installer, and on macOS a `.dmg`, in
`.local/artifacts/`. The first macOS build creates a local signing identity, and may ask for
its key once: choose **Always Allow**.

## Android

Android builds run on Linux or macOS. See the
[development environment](https://github.com/rufin-app/rufin/blob/master/CONTRIBUTING.md#android)
for the SDK, NDK and GStreamer setup.
