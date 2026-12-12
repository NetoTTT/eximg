# ExImg

A fast, lightweight reference image viewer for artists, built in Rust.

ExImg is a small floating window meant to sit next to (or on top of) your
drawing canvas so you always have a reference image at hand. It resizes and
zooms freely, adapts to whatever image you throw at it, and can pin itself
above other windows without getting in the way of your drawing.

## Demo

**Resizing, drag and drop, and pinning to top (`T`)**

![Resizing, drag and drop, and pin to top](docs/media/resize-drop-pin.gif)

**Copy/paste with `V`**

![Copy and paste with V](docs/media/copy-paste.gif)

**Click-through overlay (`Ctrl+Alt+P`)**

![Click-through overlay with Ctrl+Alt+P](docs/media/click-through.gif)

**History window**

![History window](docs/media/history.gif)

**Mirror image with `M`**

![Mirror image with M](docs/media/mirror.gif)

## Features

- Resizable, zoomable window that fits itself to the image's size and aspect
  ratio.
- Drag and drop a file onto the window to swap the reference image.
- Paste an image directly from the clipboard (`V`).
- Pin to top (`T`): the window becomes borderless and fully transparent, so
  only the image itself is visible over whatever is behind it.
- Click-through overlay mode (`Ctrl+Alt+P`, global shortcut): lets mouse
  clicks pass straight through the window to the app underneath, so you don't
  have to move the reference out of the way to keep drawing.
- History window (`H`) with thumbnails of previously viewed/pasted images.
  Pasted images are kept in an internal folder; files opened from disk are
  only referenced by path.
- Remembers window position and size between launches.
- "Open at original size" option when an image is loaded without resizing
  the window (e.g. from history or paste), so you can still see it at native
  resolution on demand.
- English/Portuguese UI language, switchable from the Settings menu
  (defaults to English) and remembered between launches.
- Mirror (`M`): flips the image horizontally, handy for spotting proportion
  and drawing mistakes.
- Rotate 90 degrees (`Q` / `E`), without re-decoding the image.
- Grayscale value check (`G`), combinable with mirror.
- Adjustable image opacity (`Ctrl+Up` / `Ctrl+Down` or the Settings slider),
  remembered between launches; handy for tracing together with click-through.
- Composition grid overlay (`Ctrl+G`): rule of thirds, 4x4 grid or diagonals;
  follows zoom, pan and rotation.
- Browse the other images in the same folder (`Left` / `Right`), decoded in
  the background so the UI never stalls. Dropping several files at once
  browses just those.

## Controls

| Action                     | Default shortcut / control              |
| --------------------------- | --------------------------------------- |
| Paste image from clipboard  | `V` or `Ctrl+V`, or the "Paste" button  |
| Drag and drop a file        | Drop it anywhere on the window          |
| Zoom                        | Mouse wheel, or `+` / `=` and `-`       |
| Pan                         | Left-click drag                         |
| Fit image to window         | `F` (press again to go back)            |
| Reset zoom to 100%          | `R` (press again to go back)            |
| Pin to top / transparent overlay | `T`                                 |
| Move window while pinned    | Right-click drag                        |
| Interact while pinned       | Hold `Alt`                              |
| Toggle history window       | `H`                                     |
| Previous / next image in folder | `Left` / `Right` or `Page Up` / `Page Down` |
| Previous / next history image | `Ctrl+Left` / `Ctrl+Right`            |
| Rotate 90 degrees left / right | `Q` / `E` (or `Ctrl+R` for right)    |
| Grayscale (value check)     | `G`, or the "Values" button             |
| Image opacity               | `Ctrl+Up` / `Ctrl+Down` (10% steps), or the slider in Settings |
| Composition grid            | `Ctrl+G` cycles Off / Thirds / 4x4 / Diagonals |
| Click-through overlay       | `Ctrl+Alt+P` (global, works without focus) |
| Mirror image horizontally   | `M`                                     |
| Show shortcuts (help)       | `F1` or `?`                             |
| Close help / editor / history | `Esc`                                 |
| Quit                        | `Ctrl+W`                                |

The toolbar is an icon overlay that appears when the mouse is near the top
of the window (or while `Alt` is held when pinned) and hides itself after
about a second, so the image keeps the whole window. Hover any icon to see
its name and current shortcut. Size, zoom, folder position and messages
appear briefly in a chip at the bottom-left. In the history window,
right-click a thumbnail for Open / Open at original size / Remove.

Shortcuts never use Shift (it clashes with drawing apps) and must match
exactly, so `Ctrl+R` does not trigger `R`. Every keyboard shortcut,
including the global one, can be changed in Settings > Shortcuts; the
table is saved in `settings.json`.

## Building

Requires a recent Rust toolchain.

```
cargo build --release
```

The binary is produced at `target/release/eximg.exe`.

## Packaging an installer

Installers are built with [`cargo-packager`](https://github.com/crabnebula-dev/cargo-packager):

```
cargo install cargo-packager --locked
cargo packager --release
```

This produces an NSIS installer in `dist/`. The packaging metadata lives in
the `[package.metadata.packager]` section of `Cargo.toml`.

A GitHub Actions workflow (`.github/workflows/release.yml`) builds and
publishes this installer automatically whenever a `v*.*.*` tag is pushed.

## Antivirus warnings

ExImg is unsigned, so some antivirus tools or SmartScreen may flag it. Release
builds never use UPX or other packers, ship full version info and a manifest,
and come with `SHA256SUMS.txt`. ExImg registers one global hotkey
(`RegisterHotKey`, not a keyboard hook) and reads only the Alt key state for the
Alt override. See [docs/FALSE_POSITIVES.md](docs/FALSE_POSITIVES.md) to verify a
download or report a false positive.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
