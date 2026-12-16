

https://github.com/user-attachments/assets/5db9c70a-edbc-4385-ad62-07b4d8ebf860

# Screenward

**[Download Screenward.exe for Windows 11 x64](https://github.com/Abhay-coding/Screenward/releases/latest/download/Screenward.exe)** · [Portable ZIP](https://github.com/Abhay-coding/Screenward/releases/latest/download/Screenward-windows-x64.zip) · [Release notes and checksums](https://github.com/Abhay-coding/Screenward/releases/latest)

Screenward is a small Windows 11 tray app for people who use two screens. Keep working on your external monitor, leave the mouse on your laptop, and open a new window with the keyboard. By default, the new window opens beside your work.

[![Watch the Screenward launch video](docs/screenward.jpg)](docs/screenward.mp4)

[Watch the 20-second animated demo](docs/screenward.mp4) · [Video credits](docs/credits.txt)

## Run it on Windows 11 x64

1. [Download Screenward.exe](https://github.com/Abhay-coding/Screenward/releases/latest/download/Screenward.exe) and save it in a folder you want to keep. If you chose the ZIP, extract it first.
2. Double-click **Screenward.exe**. There’s no setup window or terminal.
3. Find the Screenward icon near the clock. Click **^** if it’s hidden, then right-click the icon to see the controls.

No administrator access or Windhawk required. The executable is unsigned, so Windows may show a warning. To update, exit Screenward from the tray before replacing the EXE.

## Choose where windows open

| Tray option | What it does |
| --- | --- |
| **Follow last work window** (default) | Opens new windows on the screen you were using. If there’s no recent work window, it follows the mouse. |
| **Follow cursor** | Opens new windows on the screen under your pointer. |
| **Native Alt+Tab follows cursor** | Moves the Windows switcher to the pointer’s screen on compatible builds. This works independently of the two modes above. |

Choose **Pause placement for 10 minutes** for a break or **Exit Screenward** to quit.

Screenward leaves the primary display alone. It skips existing windows, most dialogs, maximized windows and fullscreen apps. Classic **Win+R** is an exception. Some apps control their own position. If Windows uses an unrecognized switcher, Alt+Tab stays where Windows puts it.

## Only have the source code?

Install [Rust with rustup](https://rustup.rs/), reopen PowerShell in the project folder, and run these commands.

```powershell
.\build.ps1
Start-Process .\dist\Screenward.exe
```

The first build needs internet access. The script creates the EXE and portable ZIP in `dist`.

[Build options, compatibility notes and two-screen tests](docs/guide.md)
