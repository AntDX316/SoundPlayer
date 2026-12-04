# SoundPlayer

SoundPlayer is a desktop audio player with spectrum visualization, a searchable library, folders, playlists, shuffle and repeat. Version 1.2.0 for Windows x64 uses Rust, Tauri and WebView2. GitHub Releases provides a per-user installer and a portable ZIP.

The default launch and release build commands use Rust. The Windows packaging command produces the installer and portable ZIP. The macOS and Linux packaging commands build Rust archives on their respective platforms. The player loads audio on demand, remembers playback position and volume, and bundles its interface assets for offline use. Native file dialogs handle ZIP library backups.

Restores validate incoming tracks before replacing the library. To transfer a library from the Electron version, export its ZIP and open it in the Rust player.

Windows testing covered installation and removal, playback, exit and relaunch, and byte-for-byte ZIP backup and restore. The browser interface stacks the library and player in phone portrait for touch playback. See the [detailed project guide](https://github.com/AntDX316/SoundPlayer/blob/b1a55ee375720722eab840212825ed5f49894d32/README.md) for the original setup and usage notes.
