<div align="center">
<img src="./assets/brand/azr-liquid-glass.png" width="144" alt="Azr Logo">
<h1>Azr — Zane's personal edition</h1>
<p>macOS-style desktop customization for Windows 11.</p>

[English](README.md) · [Tiếng Việt](README.vi.md)

[![Build](https://github.com/nht2k4y/AzrThemeMacOsWin64/actions/workflows/ci.yml/badge.svg)](https://github.com/nht2k4y/AzrThemeMacOsWin64/actions/workflows/ci.yml)
![Windows 11](https://img.shields.io/badge/Windows-11-0078D4)
[![License](https://img.shields.io/badge/license-PolyForm%20Noncommercial-64748b)](LICENSE.md)
</div>

> **This is a personal fork.** Azr is created by **[Ericismee](https://github.com/Ericismee)**; the original source lives at **[github.com/Ericismee/Azr](https://github.com/Ericismee/Azr)**. All credit and copyright for Azr belong to the original author. This repository is **Zane**'s ([nht2k4y](https://github.com/nht2k4y)) version, modified to suit personal preferences. It is not an official release and is not affiliated with the author.

Azr is a desktop customization app for **Windows 11**, inspired by macOS: a Dock, Dynamic Island, menu bar, quick controls, desktop widgets, Launchpad and Quick Search. Available in English and Vietnamese.

## What this edition changes

- **Web apps get their own Dock icon.** Web apps installed from Chrome, Edge or Brave (such as Messenger) show as separate apps on the Dock, as they do on the Windows taskbar, instead of being grouped with the browser.
- **Windows key opens Quick Search.** New option under *Settings → Quick Search → Windows key opens Quick Search*. When on, a lone Windows key press opens Azr's Quick Search instead of Start; combinations such as Win+S, Win+X and Win+R keep working. Off by default.
- **Windows' own right-click menu in Quick Search and Launchpad.** Right-clicking an app or file shows the real Windows context menu: *Run as administrator*, *Open file location*, *Pin to Start*, *Uninstall*, and so on. Files also get an *Open file location* item.
- **Run as administrator from the keyboard.** Press **Ctrl+Shift+Enter**, or **Ctrl+Shift+click** a result, to start it elevated, just like Windows Start.

Everything else is unchanged from the original.

## Main features (from the original)

- **Dock and Launchpad:** Access frequently used apps, browse your applications, and open Downloads or Recycle Bin, with hover magnification and icon customization.
- **Dynamic Island:** Clock, music controls, a timer and a file shelf.
- **Menu bar and quick controls:** System status plus sound, display and connectivity controls.
- **Desktop widgets:** Clock, calendar, battery status and system usage.
- **Search and window tools:** Find applications, switch windows and assign actions to screen corners.
- **Appearance customization:** Light or dark themes, glass surfaces, transparency, colors, icon styles, Dock shape and menu logo.

## Screenshots

<details>
<summary>Click to view screenshots (from the original project)</summary>

<p align="center">
<a href="docs/assets/settings-appearance.png"><img src="docs/assets/settings-appearance-preview.jpg" alt="Azr appearance settings"></a>
<br><em>Figure 1. Azr settings.</em>
</p>

<p align="center">
<a href="docs/assets/quick-controls.png"><img src="docs/assets/quick-controls-preview.jpg" alt="Quick controls"></a>
<br><em>Figure 2. Quick controls.</em>
</p>

<p align="center">
<a href="docs/assets/dynamic-island-media.png"><img src="docs/assets/dynamic-island-media-preview.jpg" alt="Dynamic Island media controls"></a>
<br><em>Figure 3. Dynamic Island.</em>
</p>

<p align="center">
<a href="docs/assets/launchpad.png"><img src="docs/assets/launchpad-preview.jpg" alt="Launchpad"></a>
<br><em>Figure 4. Launchpad.</em>
</p>

<p align="center">
<a href="docs/assets/quick-search.png"><img src="docs/assets/quick-search-preview.jpg" alt="Quick Search"></a>
<br><em>Figure 5. Quick Search.</em>
</p>

</details>

## Install and run

This edition is meant to be **built from source** (see the [build guide](docs/BUILD.md)). If this repository has [Releases](https://github.com/nht2k4y/AzrThemeMacOsWin64/releases), you can download the portable ZIP there: extract the whole archive, then open `azr.exe`.

Notes:

- The executables are **unsigned**. Windows (Smart App Control / SmartScreen) may block or warn about them.
- The in-app **Check for updates** button fetches new versions from [this repository's Releases](https://github.com/nht2k4y/AzrThemeMacOsWin64/releases).

## Configuration and privacy

Autostart, taskbar takeover, clipboard history, online lyrics, local file sharing and the Windows key option are all **off by default**. Settings live in `%APPDATA%\Azr`. The companion process helps restore the taskbar if takeover is enabled and Azr stops unexpectedly.

Online lyrics use an external service. Local file sharing uses unencrypted HTTP and should only be enabled on a trusted network. To remove the portable version, disable autostart, exit the app and delete the extracted folder; also delete `%APPDATA%\Azr` if you want to erase settings.

## Reporting problems

Report bugs or suggestions in [this repository's Issues](https://github.com/nht2k4y/AzrThemeMacOsWin64/issues).

## License and credits

- Azr © [Ericismee](https://github.com/Ericismee) — original source: [github.com/Ericismee/Azr](https://github.com/Ericismee/Azr).
- This modified edition by Zane ([nht2k4y](https://github.com/nht2k4y)) is distributed under the same **[PolyForm Noncommercial 1.0.0](LICENSE.md)** license: **noncommercial use only**. Anyone redistributing it must include this license.
- [Third-party components](legal/THIRD-PARTY-LICENSES.md).

Azr is an independent Windows project, not affiliated with Apple or Microsoft.
