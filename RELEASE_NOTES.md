MarkView 2.3.0 can open a whole folder, and reloads files changed by other programs.

New:

- Open a folder to list all its Markdown files in a sidebar, grouped by subfolder, with a search button to filter them. Open it from the Open menu, with Ctrl+Shift+O, by dropping a folder on the window, or from a terminal with `markview .`. F9 or the button at the top left shows or hides the sidebar.
- F5 reloads the current file from disk and keeps your place. Ctrl+Shift+R also clears the preview cache, so changed images load again.
- On Flatpak, add `alias markview='flatpak run com.v8v88v8v88.MarkView'` to your shell to run `markview .` from any folder.
- While you type, the hidden header bar no longer comes back every time the mouse moves. It comes back when the pointer reaches the top of the window, when you stop typing, or when you click outside the editor.
- Browse Files and Open Folder have different icons.

Downloads:

- **Windows**: extract the `x86_64-pc-windows-gnu.zip` and run `bin\markview.exe`. The preview uses Microsoft Edge WebView2, which comes with Windows 10 and 11.
- **macOS (Apple Silicon)**: open the `.dmg` and drag MarkView to Applications. The app isn't signed with an Apple Developer ID, so the first time macOS says it can't verify it: click **Done**, then go to **System Settings > Privacy & Security** and click **Open Anyway**.
- **Linux**: Flatpak or tarball. MarkView needs GTK 4.24, libadwaita 1.10 and GtkSourceView 5.22.

Known issues on Windows and macOS: app shortcuts don't work while the preview has focus (#3), toasts can be hidden behind the preview (#4), the preview is blank in the tab overview (#5), and hovering over the preview doesn't reveal the hidden header bar (#6). On macOS the preview can't get keyboard focus (#7) and the app closes after exporting to PDF (#2).
