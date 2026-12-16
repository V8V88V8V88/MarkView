<div align="center">
  <img src="images/markview-logo.png" alt="MarkView" width="150" />
  <h1>MarkView</h1>
  <p>A Markdown editor with a live preview, for Linux, Windows and macOS.</p>
  <p>
    <a href="https://github.com/V8V88V8V88/MarkView/releases/latest"><img src="https://img.shields.io/github/v/release/V8V88V8V88/MarkView?label=release" alt="Latest release" /></a>
    <a href="https://github.com/V8V88V8V88/MarkView/releases"><img src="https://img.shields.io/github/downloads/V8V88V8V88/MarkView/total" alt="Downloads" /></a>
    <img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-blue" alt="Platforms" />
    <a href="LICENSE"><img src="https://img.shields.io/github/license/V8V88V8V88/MarkView" alt="License" /></a>
  </p>
</div>

![MarkView](screenshot.png)

<p align="center">
  <img src="images/sidebar.png" alt="Folder sidebar" width="49%" />
  <img src="images/tab-overview.png" alt="Tab overview" width="49%" />
</p>

Write Markdown on the left and see it rendered on the right as you type. Built with Rust, GTK 4 and libadwaita on every platform. The preview uses each system's own web engine: WebKitGTK on Linux, Microsoft Edge WebView2 on Windows and WebKit (WKWebView) on macOS.

## Features

- Live preview rendered by the system web engine, updated in place as you type
- Tabs with a tab overview, and a searchable list of recently opened files and folders
- Open a folder to list all its Markdown files in a sidebar, and rename or delete them from there
- Reload a file changed by another program with F5, or reload and clear the preview cache with Ctrl+Shift+R
- Preview follows the system accent color, document font and light/dark style
- Editor, split and preview layouts with animated switching, stacking vertically on narrow windows
- GtkSourceView editor with Markdown highlighting, 27 color schemes that switch light/dark with the system, line numbers, wrapping and optional Vim keybindings
- Formatting toolbar and shortcuts for bold, italic, strikethrough, headings, lists, task lists, quotes, code, links, images, tables and horizontal lines
- Find and replace with match count, case and regex options
- GitHub-style alerts (`> [!NOTE]`, `> [!WARNING]`, …), footnotes, task lists, tables, definition lists and sub/superscript
- YAML front matter can be shown, hidden or rendered as text
- Asks before closing or opening over unsaved changes
- Open files by dragging them in; links open in your browser, links to other Markdown files open in MarkView
- Export to PDF

## Install

Download the build for your platform from the [latest release](https://github.com/V8V88V8V88/MarkView/releases/latest).

- **Linux**: install the `.flatpak` bundle, or extract the x86_64 tarball and run `./markview`. The tarball needs GTK 4.24+, libadwaita 1.10+, GtkSourceView 5.22+ and WebKitGTK 6.0 installed.
- **Windows** (x86_64): extract the zip and run `bin\markview.exe`. GTK and its libraries are included. The preview needs the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/), which ships with Windows 10 and 11.
- **macOS** (Apple Silicon): open the `.dmg` and drag MarkView to Applications. GTK and its libraries are included. MarkView isn't signed with an Apple Developer ID, so the first time you open it macOS says it can't verify the app. Click **Done**, open **System Settings > Privacy & Security**, scroll down and click **Open Anyway**.

## Command line

```bash
markview notes.md   # open a file
markview .          # open the current folder in the sidebar
```

The Flatpak command is `flatpak run com.v8v88v8v88.MarkView`. To type `markview` instead, add an alias:

```bash
alias markview='flatpak run com.v8v88v8v88.MarkView'                # bash, zsh
alias --save markview 'flatpak run com.v8v88v8v88.MarkView'         # fish
```

## Build from source

You need Rust and the development packages for GTK 4.24+, libadwaita 1.10+ and GtkSourceView 5.22+. On Linux you also need WebKitGTK 6.0.

```bash
git clone https://github.com/V8V88V8V88/MarkView.git
cd MarkView
cargo run --release
```

Installing the libraries:

```bash
# Fedora
sudo dnf install gtk4-devel libadwaita-devel gtksourceview5-devel webkitgtk6.0-devel

# macOS
brew install pkgconf gtk4 libadwaita gtksourceview5 adwaita-icon-theme

# Windows, in an MSYS2 UCRT64 shell (https://www.msys2.org)
pacman -S mingw-w64-ucrt-x86_64-{gtk4,libadwaita,gtksourceview5,pkgconf,gcc,rust}
```

On Windows, `scripts/bundle-windows.sh` builds a self-contained folder and zip from the MSYS2 shell (it also needs `mingw-w64-ucrt-x86_64-ntldd` and `zip`).

On macOS, `scripts/bundle-macos.sh` builds `MarkView.app` and a `.dmg` (it also needs `brew install dylibbundler`).

## Keyboard shortcuts

On macOS, Ctrl is Cmd. Every shortcut can be changed in Preferences.

| Action | Default |
|---|---|
| New tab | Ctrl+T |
| New window | Ctrl+N |
| Open / Open folder | Ctrl+O / Ctrl+Shift+O |
| Reload / Reload and clear cache | F5 / Ctrl+Shift+R |
| Save / Save As | Ctrl+S / Ctrl+Shift+S |
| Export as PDF | Ctrl+P |
| Bold / Italic | Ctrl+B / Ctrl+I |
| Strikethrough | Ctrl+Shift+X |
| Inline code | Ctrl+Shift+C |
| Link | Ctrl+K |
| Heading 1–3 | Ctrl+1–3 |
| Find and replace | Ctrl+F |
| Show or hide editor | Ctrl+E |
| Switch layout | Ctrl+L |
| Readable line length | Ctrl+R |
| Show or hide sidebar | F9 |
| Rename / delete file in the sidebar | F2 / Delete |
| Preferences | Ctrl+, |
| Keyboard shortcuts | Ctrl+? |
| Close tab / window | Ctrl+W / Ctrl+Shift+W |
| Quit | Ctrl+Q |

## License

GPL-2.0. See [LICENSE](LICENSE).
