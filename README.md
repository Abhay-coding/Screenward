<div align="center">

<img src="assets/screenward.png" width="110" alt="Screenward Logo">

# Screenward

### Your windows, where you want them.

A lightweight Windows 11 utility that makes your multi-monitor setup feel natural.

[![Download Screenward](https://img.shields.io/badge/Download-Screenward.exe-16a34a?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/Abhay-coding/Screenward/releases/latest/download/Screenward.exe)
[![Portable ZIP](https://img.shields.io/badge/Download-Portable_ZIP-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/Abhay-coding/Screenward/releases/latest/download/Screenward-windows-x64.zip)

![Windows](https://img.shields.io/badge/Windows-11%20x64-0078D4?style=flat-square)
![Rust](https://img.shields.io/badge/Built_with-Rust-orange?style=flat-square&logo=rust)
![Version](https://img.shields.io/github/v/release/Abhay-coding/Screenward?style=flat-square&color=8b5cf6)
![Downloads](https://img.shields.io/github/downloads/Abhay-coding/Screenward/total?style=flat-square&color=10b981)
![Stars](https://img.shields.io/github/stars/Abhay-coding/Screenward?style=flat-square)

[Features](#-features) • [Installation](#-installation) • [Usage](#-usage) • [Build](#-build-from-source) • [Releases](https://github.com/Abhay-coding/Screenward/releases)

</div>

---

## 🎬 See Screenward in Action

https://github.com/user-attachments/assets/5db9c70a-edbc-4385-ad62-07b4d8ebf860

[Video credits](docs/credits.txt)

## 💡 Why Screenward?

Ever been working on your external monitor, opened an application, and watched it appear on your laptop instead?

Or pressed **Alt+Tab** and had to look at another screen?

Screenward helps solve these everyday frustrations by placing new windows where you're actually working.

Your primary display stays unchanged.

## ✨ Features

| Feature | Description |
| :--- | :--- |
| 🎯 **Focus Mode** | Open new windows on the monitor you're working on. |
| 🖱️ **Cursor Mode** | Open new windows wherever your mouse pointer is. |
| ⌨️ **Native Alt+Tab** | Bring the Windows switcher to your cursor's monitor on compatible builds. |
| 🚀 **Win+R Support** | Move the classic Run dialog to your preferred monitor. |
| 🖥️ **Multiple Displays** | Handle different resolutions and display scaling. |
| ⏸️ **Quick Pause** | Pause window placement for 10 minutes. |
| 🪶 **Lightweight** | Built with Rust and native Windows APIs. |
| 🔒 **Privacy Friendly** | No keystroke recording or keyboard hooks. |
| 📦 **Portable** | No installation or administrator access required. |

## 📥 Installation

### Step 1 — Download

[![Download Now](https://img.shields.io/badge/Download_Now-Screenward.exe-16a34a?style=for-the-badge&logo=github&logoColor=white)](https://github.com/Abhay-coding/Screenward/releases/latest/download/Screenward.exe)

Alternatively, download the [portable ZIP](https://github.com/Abhay-coding/Screenward/releases/latest/download/Screenward-windows-x64.zip).

### Step 2 — Run

Double-click `Screenward.exe`.

That's it! Screenward is now running in your system tray.

### Step 3 — Customize

Find the Screenward icon near your Windows clock.

If it's hidden, click the **^** arrow and right-click the Screenward icon.

> [!NOTE]
> Screenward is portable. You don't need Rust, a terminal, Windhawk, or administrator privileges to use it.

> [!IMPORTANT]
> Screenward is currently unsigned, so Windows SmartScreen may display a warning. Download only from the official GitHub release and verify the provided checksums.

## 🎮 Usage

### 🎯 Follow Last Work Window (Default)

New windows appear on the monitor where you were last working.

For example:

- You're coding in VS Code on your external monitor.
- Your mouse is resting on your laptop screen.
- You launch a new application using your keyboard.
- Screenward places the new window on your external monitor.

If no previous work monitor is available, Screenward uses the cursor's monitor.

### 🖱️ Follow Cursor

Prefer opening applications wherever your mouse is?

Enable **Follow cursor** from the tray menu.

New windows will follow your pointer's monitor.

### ⌨️ Native Alt+Tab

Enable **Native Alt+Tab follows cursor** to bring the Windows app switcher to the monitor under your mouse.

- Keeps the original Windows switcher.
- Preserves native window previews.
- Works independently of window placement mode.
- Keeps your primary display unchanged.
- Requires no Windhawk installation.

> [!NOTE]
> Native Alt+Tab placement depends on the Windows 11 build and system language. On unsupported configurations, Windows retains its default behavior.

### ⏸️ Tray Controls

| Option | Action |
| :--- | :--- |
| Window placement | Enable or disable automatic placement. |
| Follow last work window | Use the last active work monitor. |
| Follow cursor | Use the mouse pointer's monitor. |
| Native Alt+Tab follows cursor | Toggle native switcher placement. |
| Pause placement for 10 minutes | Temporarily suspend placement. |
| Resume placement | Resume immediately. |
| Exit Screenward | Close the application. |

## 🛡️ Designed to Stay Out of Your Way

Screenward is designed to respect your existing desktop setup.

- No automatic primary display changes.
- No custom Alt+Tab replacement.
- No keyboard hooks or keystroke logging.
- No code injection into Explorer.
- No administrator privileges required.
- No intentional repositioning of existing windows.

Screenward skips most dialogs, popups, maximized windows and fullscreen applications. The classic Windows Run dialog is a supported exception.

Some applications manage their own window positions and may override placement.

## 💻 System Requirements

| Requirement | Details |
| :--- | :--- |
| Operating System | Windows 11 |
| Architecture | x64 |
| Displays | Two or more recommended |
| Administrator Access | Not required |
| Additional Software | None for the portable release |

## 🔄 Updating

1. Exit Screenward from the system tray.
2. Download the [latest release](https://github.com/Abhay-coding/Screenward/releases/latest).
3. Replace your existing `Screenward.exe`.
4. Launch the new executable.

## 🗑️ Uninstalling

1. Right-click the Screenward tray icon.
2. Select **Exit Screenward**.
3. Delete `Screenward.exe`.

No uninstaller is needed.

## 🛠️ Build from Source

Only follow these steps if you want to build or modify Screenward yourself.

### Prerequisites

- Windows 11 x64
- [Git](https://git-scm.com/downloads)
- [Rust and rustup](https://rustup.rs/)

### Clone the repository

```powershell
git clone https://github.com/Abhay-coding/Screenward.git
cd Screenward
```

### Build

```powershell
.\build.ps1
```

### Run

```powershell
Start-Process .\dist\Screenward.exe
```

The first build requires an internet connection to download the required toolchain and dependencies.

### Build Output

```text
dist/
├── Screenward.exe
├── Screenward-windows-x64.zip
└── Start here.txt
```

For additional build options and testing instructions, see the [Developer Guide](docs/guide.md).

## 🐛 Found a Bug?

[Open an issue](https://github.com/Abhay-coding/Screenward/issues/new) and include:

- Your Windows 11 build number.
- Number of connected monitors.
- Display resolutions and scaling.
- Selected Screenward mode.
- Steps to reproduce the issue.

## 🤝 Contributing

Contributions, suggestions and bug reports are welcome!

Feel free to fork the repository and submit a pull request.

---

<div align="center">

<img src="assets/screenward.png" width="65" alt="Screenward">

### Enjoying Screenward?

Give this project a ⭐ on GitHub to support its development.

[![Star Screenward](https://img.shields.io/github/stars/Abhay-coding/Screenward?style=social)](https://github.com/Abhay-coding/Screenward)

Built with ❤️ by [Abhay Kumar](https://github.com/Abhay-coding)

**Screenward — Your windows, where you want them.**

</div>
