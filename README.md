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

Write Markdown on one side and see the finished page on the other, updating as you type. MarkView runs on Linux, Windows and macOS, and looks and feels like a GNOME app.

## Features

### Writing

- See your document side by side with the Markdown, or switch to just the editor or just the preview
- A toolbar for bold, italic, headings, lists, checklists, quotes, code, links, images and tables, with keyboard shortcuts for the common ones
- Lists, quotes and tables continue on their own when you press Enter
- Find and replace, with options to match case or use regular expressions
- Line numbers, 27 color themes and Vim keys for the editor, if you want them

### Files and folders

- Open several files in tabs, and see all of them at once in the tab overview
- Open a whole folder to list its Markdown and text files in a sidebar with folders you can expand and collapse, and rename or delete files right there
- Open any other text file too: `.txt`, `LICENSE`, `.env` and code show up exactly as written. Turn off **Show Code Files** in Preferences to keep code out of the sidebar
- Reopen recent files and folders from the Open button
- Press F5 to reload a file that another program changed, or Ctrl+Shift+R to also reload its images
- Drag a file onto the window to open it, or run `markview .` in a terminal to open the current folder
- MarkView asks before you close a file with unsaved changes

### Looks

- Follows your system's light or dark style, accent color and fonts
- The header bar hides while you type and comes back when you need it

### Markdown support

- GitHub-style tables, task lists, footnotes and alerts like `> [!NOTE]`, plus definition lists and sub/superscript
- LaTeX math: write `$E = mc^2$` in a line, or `$$...$$` for a formula on its own line
- Front matter at the top of a file can be shown, hidden or shown as plain text
- Links open in your browser, and links to other Markdown or text files open in MarkView
- Export any document to PDF

## Install

Get the latest build from [Releases](https://github.com/V8V88V8V88/MarkView/releases/latest).

- **Linux**: the `.flatpak` bundle, or the tarball (needs GTK 4.24, libadwaita 1.10, GtkSourceView 5.22 and WebKitGTK 6.0).
- **Windows**: extract the zip and run `bin\markview.exe`.
- **macOS** (Apple Silicon): drag MarkView from the `.dmg` to Applications. The app isn't signed, so the first time, click **Done**, then **Open Anyway** in **System Settings > Privacy & Security**.

## Command line

```bash
markview notes.md
markview .
```

On Flatpak, add an alias first: `alias markview='flatpak run com.v8v88v8v88.MarkView'`

## Build from source

```bash
# Fedora
sudo dnf install gtk4-devel libadwaita-devel gtksourceview5-devel webkitgtk6.0-devel
# macOS
brew install pkgconf gtk4 libadwaita gtksourceview5 adwaita-icon-theme
# Windows (MSYS2 UCRT64 shell)
pacman -S mingw-w64-ucrt-x86_64-{gtk4,libadwaita,gtksourceview5,pkgconf,gcc,rust}

git clone https://github.com/V8V88V8V88/MarkView.git
cd MarkView
cargo run --release
```

`scripts/bundle-windows.sh` and `scripts/bundle-macos.sh` build the Windows zip and the macOS `.dmg`.

## Keyboard shortcuts

On macOS, use Cmd instead of Ctrl. Press Ctrl+? in the app for the full list; all of them can be changed in Preferences.

| Action | Shortcut |
|---|---|
| Open file / folder | Ctrl+O / Ctrl+Shift+O |
| Save | Ctrl+S |
| Reload | F5 |
| Find and replace | Ctrl+F |
| Switch layout | Ctrl+L |
| Show or hide sidebar | F9 |
| Bold / Italic / Link | Ctrl+B / Ctrl+I / Ctrl+K |
| Export as PDF | Ctrl+P |

## License

GPL-2.0. See [LICENSE](LICENSE).
