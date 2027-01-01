<p align="center">
  <b>English</b> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/Barn4FN/BarneGram">
    <img src=".github/banner.png" alt="BarneGram — Your Telegram. Your way." width="100%">
  </a>
</p>

<h1 align="center">BarneGram</h1>

<p align="center">
  <b>Your Telegram. Your way.</b><br>
  BarneGram is an independent Windows build of Telegram Desktop 7.5.4 with its own blue identity,<br>
  everyday chat tools, live wallpapers, deep customization and built-in GitHub updates.
</p>

<p align="center">
  <a href="https://github.com/Barn4FN/BarneGram/releases"><b>Download</b></a> ·
  <a href="https://t.me/BarneGram">Telegram channel</a> ·
  <a href="https://t.me/BarneBR">Author</a> ·
  <a href="https://github.com/Barn4FN/BarneGram/actions/workflows/barnegram-windows.yml">Windows builds</a> ·
  <a href="BarneGramRust/README.md">Rust modules</a> ·
  <a href="docs/releases/v1.1.0.md">Changes in v1.1.0</a> ·
  <a href="docs/building-win.md">Build guide</a> ·
  <a href="https://github.com/Barn4FN/BarneGram/releases">What's new</a> ·
  <a href="https://github.com/Barn4FN/BarneGram/issues">Report an issue</a>
</p>

<p align="center">
  <a href="https://github.com/Barn4FN/BarneGram/releases"><img src="https://img.shields.io/github/v/release/Barn4FN/BarneGram?style=flat-square&label=release&color=2AABEE&labelColor=1f2937" alt="Latest release"></a>
  <a href="https://github.com/Barn4FN/BarneGram/releases"><img src="https://img.shields.io/github/downloads/Barn4FN/BarneGram/total?style=flat-square&label=downloads&color=2AABEE&labelColor=1f2937" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-2AABEE?style=flat-square&labelColor=1f2937" alt="Windows 10/11 x64">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Barn4FN/BarneGram?style=flat-square&label=license&color=2EA043&labelColor=1f2937" alt="License GPL-3.0-or-later"></a>
  <a href="https://t.me/BarneGram"><img src="https://img.shields.io/badge/Telegram-@BarneGram-26A5E4?style=flat-square&logo=telegram&logoColor=white&labelColor=1f2937" alt="Telegram @BarneGram"></a>
  <a href="https://t.me/BarneBR"><img src="https://img.shields.io/badge/author-@BarneBR-26A5E4?style=flat-square&logo=telegram&logoColor=white&labelColor=1f2937" alt="Author @BarneBR"></a>
</p>

---

## What BarneGram offers

| Feature | What you can do |
| :--- | :--- |
| **Chats & messages** | Switch the chat list to a grid with adjustable tiles, use compact mode, an unread-only shortcut and an Archive shortcut in the chat header. Search inside a user's messages, send private replies, forward without the original author, select up to 1000 messages, bulk-delete your own messages, mute reaction notifications and hide Stories. Timestamps with seconds, auto-refreshed subscriber counters, forward counters on channel posts, account IDs and copyable protected content are included too. |
| **Media** | Fit photos and videos to the window on open, adjust video volume with the mouse wheel and send photos and videos in higher quality by default. Show media resolution, select media in fullscreen and widen the media sending dialog. |
| **Live wallpapers & extras** | Live wallpaper engine with global or per-chat backgrounds, optional playback while minimized and cache management. Built-in currency converter with selectable target currencies, quote image generator, PIN-protected secret folders inside the Archive, a "Recently read" posts section and extra notification actions. |
| **Menu & interface** | Tune the side menu: proxy settings, quick account switching on right-click, hide profile, account, news, wallet, group, channel, contacts, calls, night mode and Saved Messages entries, and pin favorite channels or chats. Trim context menus, hide rarely used items or move formatting tools into the main menu. |
| **Branding & updates** | Two launcher icons — the blue paper-plane icon and an orange alternative — plus a standalone Windows installer. Built-in GitHub updater checks for new releases silently in the background and installs them in one click. |

Everything is grouped into three dedicated BarneGram settings tabs: **Media & Chats**, **Live Wallpapers & Extras** and **Menu & Interface**.

## Installation

1. Download the latest installer from the [Releases](https://github.com/Barn4FN/BarneGram/releases) page — look for `BarneGram-<version>-x64-setup.exe`.
2. Run the installer. It installs per-user, requires no administrator rights, supports clean installs and upgrades, and offers a desktop shortcut.
3. Launch **BarneGram** from the Start menu or the desktop shortcut.

> **Requirements:** Windows 10 or 11 (x64). The installer is not code-signed, so Windows SmartScreen may warn you — click **More info → Run anyway**.

## Automatic updates

BarneGram keeps itself up to date through GitHub Releases. It silently checks the latest release a few seconds after launch (this can be turned off in BarneGram settings) and shows an **Install** pill at the top of the chat list when a newer version is available. You can also switch on **Update Telegram to beta versions** or press **Update Telegram to beta version** in BarneGram settings to receive prereleases. When a newer version is published with a `*-x64-setup.exe` asset, BarneGram downloads it, verifies its size and SHA-256 digest, runs the installer and restarts automatically.

## Building from source

The desktop client links [six Rust modules](BarneGramRust/README.md) directly into BarneGram.exe. Telegram Desktop and AyuGram provide the existing Qt interface. See the [Windows x64 build guide](docs/building-win.md).

You will need Windows 10/11 x64, Visual Studio with MSVC v143 and Windows 11 SDK, Qt 6.12.1, Python 3.10+, Git, Rust 1.85+, CMake/Ninja and Inno Setup 6 for the installer.

```powershell
git clone --recursive https://github.com/Barn4FN/BarneGram.git
```

## License and credits

BarneGram is free software: you can redistribute it and/or modify it under the terms of the **GNU General Public License v3.0** with the OpenSSL exception. See [LICENSE](LICENSE) and [LEGAL](LEGAL) for the full texts.

BarneGram is an independent fork built on top of [Telegram Desktop](https://github.com/telegramdesktop/tdesktop); the original copyright and license notices are kept in the source tree. BarneGram is not affiliated with Telegram or its developers.

- **Maintainer:** [Barn4FN](https://github.com/Barn4FN)
- **Telegram channel:** [@BarneGram](https://t.me/BarneGram) — BarneGram news and updates
- **Author:** [@BarneBR](https://t.me/BarneBR) — author's personal channel

<p align="center"><sub>BarneGram Desktop · made with care for Telegram Desktop users</sub></p>
