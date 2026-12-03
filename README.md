# SoundPlayer 🎵


![SoundPlayer screenshot](docs/soundplayer-original-4cc310938009.png)

[![License: Apache 2.0](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
[![Electron](https://img.shields.io/badge/Electron-Latest-blue.svg)](https://www.electronjs.org/)
[![Node.js](https://img.shields.io/badge/Node.js-v24+-green.svg)](https://nodejs.org/)

SoundPlayer is a sleek, modern audio player that brings your music to life with stunning spectrum visualization.

This cross-platform application offers intuitive playlist management, smart folder organization, and essential playback features like shuffle and repeat.

With its beautiful dark theme interface and responsive design, SoundPlayer makes managing and enjoying your music collection a breeze.

Whether you're organizing your library, creating custom playlists, or just enjoying your favorite tracks with crystal-clear audio playback, SoundPlayer provides all the tools you need in an elegant, easy-to-use package.

## Windows download

Download the [SoundPlayer 1.2.0 installer or portable ZIP](https://github.com/AntDX316/SoundPlayer/releases/tag/v1.2.0) for x64 Windows with WebView2. To transfer your Electron library, export a ZIP from the old player and open it in the Rust player.

## Run the Rust desktop player

SoundPlayer includes a Rust desktop host built with Tauri. On Windows with WebView2 and the Rust MSVC toolchain installed, run these commands from the repository root:

```sh
cargo run --locked
```

Build an optimized native executable with `cargo build --release --locked` or `npm run build`. For an unpackaged native binary, `npm run build:unpacked` writes `soundplayer-library` (or `soundplayer-library.exe` on Windows) to Cargo’s release directory. The older Electron directory build is available with `npm run build:electron:unpacked`. On Windows, `npm run build:win` packages the Rust portable ZIP and installer with PowerShell 7 and NSIS 3 on PATH.

The existing `npm start` shortcut also launches the Rust player. Use `npm run start:electron` to open the older Electron profile and export its library.

The native build requires no Node.js or npm installation. Cargo embeds the player UI, ZIP library and icon font in the executable. The Open and Save library dialogs grant the Rust host access to the selected ZIP. The Rust player uses a separate WebView profile.

On macOS or Linux, run `bash native/package-unix.sh` to build the native archive at `target/SoundPlayer.tar.gz`. The corresponding npm shortcuts are `npm run build:mac` and `npm run build:linux`.

To package the Rust player on Windows, run `.\native\package-windows.ps1` from PowerShell. Extract `native/target/SoundPlayer-Windows-portable.zip` and launch `SoundPlayer.exe` on a Windows PC with WebView2 installed.

For a per-user Windows installation, download SoundPlayer-Rust-Setup.exe from the Windows release. It adds a Start menu shortcut and an entry in Installed apps. WebView2 is required. To build the installer, run the portable packaging script above, then run `makensis native/windows-installer.nsi` with NSIS 3.

## Version 1.1.1

Renamed the repository and desktop branding to SoundPlayer. Existing library profiles and installer identity are preserved.

## Version 1.1 improvements

Library startup now restores metadata only and reads audio when selected. Existing ArrayBuffer libraries remain compatible without a destructive migration. Imports store Blobs directly, and portable ZIP exports include audio and folders without recompressing media. Audio is still copied into app storage; native file-reference mode is not included.

Restores validate metadata and audio entries, stage incoming files, and atomically replace the prior library. Invalid or cancelled restores preserve existing data. Limits: 20,000 tracks, 512 MiB per track, 2 GiB total uncompressed audio, and 5 MiB metadata. Save/load a ZIP backup before replacing a library. This version preserves app data on uninstall; older uninstallers may still delete their application data.

Volume and position persist, and tracks resume when you press Play without autoplay. Shuffle avoids repeats within a cycle; Previous follows session playback history. Media-session actions support system playback controls where available. JSZip and icon fonts are bundled for offline use. User labels are escaped, IPC senders are validated, and file access is restricted to native-dialog-selected ZIPs with atomic output replacement.

Electron and build dependencies were updated; unused FFmpeg packaging was removed. The Windows installer is unsigned unless a certificate is configured. macOS/Linux packaging remains available but was not validated in this Windows update.

### Measured library restoration

On a synthetic 64-track, 64 MiB library, three trials per version on the same Windows machine and Electron 45.2.3 runtime gave median library-state restoration of **124.1 ms before and 1.4 ms after**. Startup audio reads fell from 64 MiB/64 requests to zero. This measures the restoration step, not total startup; audio reads now happen on selection.

```bash
npm ci
npm run test:electron:unit
npm run test:electron
node tests/benchmark.cjs 8ae4c94236752a4cb56529beea0582716e38f53f
npm run build:electron:win
```

Integration tests use isolated temporary profiles, never your normal library. The same tests can target the packaged executable by setting `SOUNDPLAYER_EXECUTABLE` to its absolute path. The Windows CI workflow runs both development and packaged tests.

## ✨ Features

- 🎵 Audio playback with spectrum visualization
- 🔍 **Real-time search** - Find your music instantly as you type
- 📁 Folder organization for your music
- 📋 Playlist management with shuffle and repeat
- 🎯 **Auto-scroll** - Automatically scroll to the currently playing track
- 🎨 Modern dark theme interface
- 💾 Save/Load library functionality
- 🔊 Volume and seek controls
- 📱 Responsive design

Run `cargo test --locked` or `npm test` for native checks. On Windows the suite launches the Rust player in a temporary WebView2 profile, imports three WAV files, checks playback, seeking, volume, and search, then reloads and verifies playback resumes at the saved position.

## Electron compatibility build

Automatic GitHub checks build and test the Rust player. Run the SoundPlayer checks workflow with Electron compatibility enabled to test the legacy export build.

### Prerequisites

- [Node.js](https://nodejs.org/) (v24 or higher)
- npm (comes with Node.js)

### Installation

#### Method 1: Download Executable (Recommended)

1. Download the appropriate file for your system:
   - Windows: `SoundPlayer-Setup.exe` (installer) or `SoundPlayer-Portable.exe`
   - macOS: `SoundPlayer.dmg`
   - Linux: `SoundPlayer.AppImage` or `soundplayer.deb`
2. Run the downloaded file
3. Start enjoying your music!

#### Method 2: Build from Source

```bash
# Clone the repository
git clone https://github.com/AntDX316/SoundPlayer.git
cd SoundPlayer

# Install dependencies
npm install

# Start the application
npm run start:electron

# Build for your platform (optional)
npm run build:electron
```

## 📖 Usage

1. **Launch the Application**
   - Double-click the executable or run `cargo run --locked` if using source code
   - The application will open in a new window

2. **Add Music**
   - Click the "UPLOAD SOUND FILES" button
   - Select one or more audio files
   - Files will be added to your library

3. **Search Your Music**
   - Use the search bar at the top to find files instantly
   - Search is case-insensitive and searches file names
   - Click the "×" button or press Escape to clear search
   - Use `Ctrl+F` to quickly focus the search bar

4. **Organize Music**
   - Create folders using the "NEW FOLDER" button
   - Folders are automatically saved and persist between sessions (even empty folders)
   - Rename folders by clicking the edit icon next to the folder name
   - Delete folders using the delete icon (files will be moved to "All Files")
   - Use the "All Files" view to see everything
   - Click any folder to switch between different collections

5. **Playback Controls**
   - Play/Pause: Space bar or click play button
   - Next/Previous: Arrow buttons or keyboard arrows
   - Volume: Slider in bottom right
   - Seek: Progress bar below visualization

6. **Playlist Features**
   - Shuffle: Toggle shuffle mode (mutually exclusive with repeat)
   - Repeat: Toggle repeat one/all (mutually exclusive with shuffle)
   - Auto-scroll: Toggle automatic scrolling to the currently playing track (enabled by default)
   - Click tracks to play them

7. **Save/Load Library**
   - Save: Click SAVE button to store your library organization
   - Load: Click LOAD button to restore a previously saved library
   - Note: ZIP backups include audio and folder metadata

8. **Application Menu**
   - **File Menu**: Access application controls and exit options
   - **Help Menu**: View application information and credits
   - **About Dialog**: Shows version, creator info, and application details

## ⌨️ Keyboard Shortcuts

- `Space` - Play/Pause
- `→` - Next track
- `←` - Previous track
- `Delete` - Delete individual track (using delete button on file card)
- `Ctrl+F` - Focus search bar
- `Escape` - Clear search (when search bar is focused)
- `Ctrl+Q` / `Cmd+Q` - Exit application

## 🔧 Troubleshooting

### Windows
- If you get audio playback errors, ensure your default audio device is set correctly
- For file permission errors, try running as administrator

### macOS
- If the application doesn't open, check Gatekeeper settings
- For audio permission issues, grant access in System Preferences

### Linux
- If audio doesn't work, ensure ALSA/PulseAudio is installed
- For file access issues, check folder permissions

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 👨‍💻 Author

Created by **[@AntDX316](https://twitter.com/AntDX316)**

## 📄 License

This project is licensed under the Apache License 2.0 - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Thanks to all contributors who have helped shape SoundPlayer
- Built with [Electron](https://www.electronjs.org/)
