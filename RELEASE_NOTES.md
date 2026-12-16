MarkView 2.3.1 improves the folder sidebar and the formatting toolbar.

New:

- Right-click a file in the sidebar to rename or delete it, or press F2 or Delete while the sidebar has focus. Deleting asks first and moves the file to the Trash.
- Folders you open show up in the recent files list.
- The sidebar has a search button, and its hide button sits right where the show button was, so a second click closes it again.
- The formatting toolbar wraps onto more rows when the editor is narrow, instead of pushing the editor off-screen.
- Every toolbar button now has a proper icon, including quote, code, table and horizontal line.

Downloads:

- **Windows**: extract the `x86_64-pc-windows-gnu.zip` and run `bin\markview.exe`. The preview uses Microsoft Edge WebView2, which comes with Windows 10 and 11.
- **macOS (Apple Silicon)**: open the `.dmg` and drag MarkView to Applications. The app isn't signed with an Apple Developer ID, so the first time macOS says it can't verify it: click **Done**, then go to **System Settings > Privacy & Security** and click **Open Anyway**.
- **Linux**: Flatpak or tarball. MarkView needs GTK 4.24, libadwaita 1.10 and GtkSourceView 5.22.

Known issues on Windows and macOS: app shortcuts don't work while the preview has focus (#3), toasts can be hidden behind the preview (#4), the preview is blank in the tab overview (#5), and hovering over the preview doesn't reveal the hidden header bar (#6). On macOS the preview can't get keyboard focus (#7) and the app closes after exporting to PDF (#2).
