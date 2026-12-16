## Build from source

On x64 Windows, install Rust with rustup, reopen PowerShell, and run this from the project folder. The script sets up its Rust toolchain on the first build and writes the EXE and portable ZIP to `dist/`. [Rust installer](https://rustup.rs/)

```powershell
.\build.ps1
Start-Process -FilePath (Resolve-Path 'dist\Screenward.exe')
```

Use `-Offline` once the toolchain and dependencies are cached. If you have the Visual Studio C++ Build Tools and the Windows SDK, `-Toolchain MSVC` uses that toolchain. The release accepts `--cursor` to start in cursor mode and `--verbose` for console diagnostics.

## What Screenward can place

Screenward uses the window-creation notification as its launch boundary. It snapshots the target before the new window is allowed to update its foreground history. Windows delivers these notifications asynchronously, so the app can briefly draw at its own initial position. A monitor that disappears before placement is replaced by the launch cursor monitor if still available, then by the current cursor monitor.

Screenward moves ordinary, newly created top-level windows after their first show. It also moves the classic Explorer **Win+R** dialog without using it as a work window. The newer WinUI Run dialog is outside this exception. Screenward leaves reused windows, other dialogs, popups, fullscreen and maximized windows alone. It also skips windows it cannot inspect and may be unable to move elevated windows or windows that enforce their own size or position. Placements use physical screen coordinates, fit the monitor's work area, and get one follow-up fit for an app's DPI adjustment. Window placement uses no-activation and no-Z-order flags.

Screenward runs as your normal user and keeps transient window and display state in memory. Placement uses window notifications and samples the cursor at creation. Screenward has no keyboard hook, keystroke log, or display settings changes.

## Native Alt+Tab

**Native Alt+Tab follows cursor** moves Explorer's own Task Switching window to the cursor's monitor as it opens. Windows still handles the shortcut, previews, application selection, and the window list. The placement setting for ordinary app windows is independent.

Screenward uses a window-show notification and a normal window move. This runs without Windhawk, a keyboard hook, or code loaded into Explorer. Because the move follows Windows' show event, the switcher may briefly appear at its original location. Screenward recognizes the `Task Switching` title and Explorer's `XamlExplorerHostIslandWindow` class seen on Windows 11 build 26300. Other builds or system languages may use a different identity, in which case Windows handles placement itself.

## Two-screen checks

| Action | Expected result |
| --- | --- |
| Focus VS Code on the external display. Park the pointer on the laptop. Use the keyboard to launch an app that creates a separate window. | Focus mode places it on the external display. |
| Close that new window. Select **Follow cursor**, refocus VS Code on the external display, park the pointer on the laptop, and repeat. | Cursor mode places the new window on the laptop. |
| Minimize or hide an existing window and restore it while the pointer is on the other display. | The existing window stays on its display. |
| Unplug the external display, then launch a new window. | The new window stays inside the laptop work area. Windows can independently rearrange existing windows when a display is removed. |
| Choose **Pause placement for 10 minutes**, then launch an app that normally opens on the other display. Choose **Resume placement** and repeat with a fresh window. | During pause the app uses its default placement. Once resumed, Screenward places subsequent new windows. |
| Repeat both launch modes with different scale factors and a taskbar on the target display. | The ordinary window fits inside the target work area, allowing for the app's minimum size. |
| With an app focused on one screen, park the pointer on the other and hold **Alt+Tab**. | The native Windows cards appear on the pointer's monitor. Switching continues to select apps from both displays. |
| On a system using classic Run, press **Win+R** with a regular app focused on the external display and the cursor on the laptop. | Run follows the external display in focus mode and the laptop in cursor mode. |

For the keyboard checks, Calculator is one option if it is closed first. Confirm that the launch creates a new window rather than merely activating an existing one.
