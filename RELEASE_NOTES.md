MarkView 2.2.0 is the first stable release for Windows and macOS, and adds a formatting toolbar on every platform.

New:

- Windows and macOS versions. On Windows the preview uses Microsoft Edge WebView2, on macOS the system WebKit. Shortcuts use Cmd instead of Ctrl on macOS.
- Formatting toolbar above the editor: bold, italic, strikethrough, headings, bulleted, numbered and task lists, quotes, code, links, images, tables and horizontal lines. It can be turned off in Preferences. Shortcuts: Ctrl+B, Ctrl+I, Ctrl+Shift+X, Ctrl+Shift+C, Ctrl+K and Ctrl+1–3, all changeable in Preferences.
- Pressing Enter continues lists, quotes and tables; Enter on an empty item ends them. The table button adds a row when the cursor is in a table.
- Saving shows a short "Saved" toast. Save As shows "Saved as" with the new name.
- The preview uses libadwaita's own colors.
- New Tab and Open are one button; its menu has recent files and Browse Files.
- The layout button switches layouts with one click.
- The tab overview button only shows with more than one tab.
- Line numbers are off by default.
- Windows: minimizing and maximizing the window is smoother.

Thanks to @RUPESH0409 for testing the Windows builds and reporting issues.

Downloads:

- **Windows**: extract the `x86_64-pc-windows-gnu.zip` and run `bin\markview.exe`. The preview uses Microsoft Edge WebView2, which comes with Windows 10 and 11.
- **macOS (Apple Silicon)**: open the `.dmg` and drag MarkView to Applications. The app isn't signed with an Apple Developer ID, so the first time macOS says it can't verify it: click **Done**, then go to **System Settings > Privacy & Security** and click **Open Anyway**.
- **Linux**: Flatpak or tarball. MarkView now needs GTK 4.24, libadwaita 1.10 and GtkSourceView 5.22.

Known issues on Windows and macOS: app shortcuts don't work while the preview has focus (#3), toasts can be hidden behind the preview (#4), the preview is blank in the tab overview (#5), and hovering over the preview doesn't reveal the hidden header bar (#6). On macOS the preview can't get keyboard focus (#7) and the app closes after exporting to PDF (#2).
