# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

### Development
- `cargo run --locked` - Launch the Rust desktop application
- `cargo build --release --locked` - Build the native executable
- `cargo test --locked` - Run the native checks
- `pwsh -File native/package-windows.ps1 -Installer` - Build the Windows ZIP and installer
- `bash native/package-unix.sh` - Package on macOS or Linux
- `python server.py` - Preview browser assets on port 8000

## Architecture

SoundPlayer uses a Rust Tauri desktop host with the following structure:

- **native/src/main.rs** - Tauri host for native dialogs and file access
- **index.html** - Main UI structure with sidebar (folders/controls) and main content area
- **app.js** - Core application logic as SoundPlayer class with audio processing, visualization, library management
- **styles.css** - Complete styling for dark theme UI

### Key Components

**Audio System:**
- Web Audio API with AudioContext for spectrum visualization
- HTML5 Audio element for playback
- Canvas-based spectrum analyzer visualization

**Library Management:**
- IndexedDB for persistent storage of library state and file metadata
- Folder-based organization system with drag-and-drop support
- Save/Load functionality for library backups using ZIP format

**File Architecture:**
- Files stored as Map with metadata (path, folder, duration, etc.)
- Folders stored as Map with file associations
- Real-time search filtering with case-insensitive matching

The browser UI calls Tauri commands through `native/native-bridge.js`. The Rust host grants access to ZIP paths selected in native dialogs and writes library backups atomically.
