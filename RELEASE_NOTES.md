MarkView 2.4.0 renders LaTeX math, opens any text file, and turns the sidebar into a folder tree.

New:

- LaTeX math in the preview: write `$E = mc^2$` in a line, or `$$...$$` for a formula on its own line. It works offline with nothing extra to install, and formulas are included when you export to PDF. A formula with a mistake shows its source instead.
- MarkView opens any UTF-8 text file, such as `.txt`, `LICENSE`, `.env`, code, HTML and JSON. These show up exactly as written, with syntax colors in the editor. A `.txt` file that contains Markdown is now shown as plain text too.
- The sidebar lists these files next to your Markdown. To hide code, turn off **Show Code Files** in Preferences > Editor.
- Folders in the sidebar expand and collapse, with a click or the Left and Right arrow keys. The folder of the file you have open expands on its own.
- Links to other text files, such as `[License](LICENSE)`, open in MarkView.

Improved:

- The sidebar stays fast in folders with thousands of files.

Downloads:

- **Windows**: extract the `x86_64-pc-windows-gnu.zip` and run `bin\markview.exe`. The preview uses Microsoft Edge WebView2, which comes with Windows 10 and 11.
- **macOS (Apple Silicon)**: open the `.dmg` and drag MarkView to Applications. The app isn't signed with an Apple Developer ID, so the first time macOS says it can't verify it: click **Done**, then go to **System Settings > Privacy & Security** and click **Open Anyway**.
- **Linux**: Flatpak or tarball. MarkView needs GTK 4.24, libadwaita 1.10 and GtkSourceView 5.22.

Known issues on Windows and macOS: app shortcuts don't work while the preview has focus (#3), toasts can be hidden behind the preview (#4), the preview is blank in the tab overview (#5), and hovering over the preview doesn't reveal the hidden header bar (#6). On macOS the preview can't get keyboard focus (#7) and the app closes after exporting to PDF (#2).
