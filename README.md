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

## Controls

| Action                     | Shortcut / control                     |
| --------------------------- | --------------------------------------- |
| Paste image from clipboard  | `V` (with or without Ctrl), or the "Paste" button |
| Drag and drop a file        | Drop it anywhere on the window          |
| Zoom                        | Mouse wheel                             |
| Pan                         | Left-click drag                         |
| Fit image to window         | `F`                                      |
| Reset zoom to 100%          | `R`                                      |
| Pin to top / transparent overlay | `T`                                 |
| Move window while pinned    | Right-click drag                        |
| Toggle history window       | `H`                                      |
| Click-through overlay       | `Ctrl+Alt+P` (works even without focus) |
| Mirror image horizontally   | `M`                                      |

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

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
