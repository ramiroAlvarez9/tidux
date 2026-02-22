# Tidal Client for Linux (Rust) - Features

## 1. Authentication & Session Management
- **Device Flow / OAuth2 Login:** Secure authentication using Tidal's web-based login flow.
- **Session Persistence:** Securely store tokens (refresh/access) using system keyring (e.g., `keyring-rs`).
- **User Profile:** Display user details (username, subscription status, quality tier).

## 2. Playback Control (Audio Engine)
- **High Fidelity Playback:** Support for FLAC/HiFi/Master quality streaming (decoding via `symphonia` or `rodio`).
- **Transport Controls:** Play, Pause, Next, Previous, Seek, Shuffle, Repeat (Track/Album/Playlist).
- **Volume Control:** Independent volume slider with system integration.
- **Output Device Selection:** Choose audio output device (PulseAudio, PipeWire, ALSA).
- **Gapless Playback:** Seamless transition between tracks.

## 3. Library Management
- **My Collection:** Browse saved Artists, Albums, Playlists, and Tracks.
- **Favorites:** Add/Remove items from favorites (heart icon).
- **Playlists:** Create, Edit, Delete playlists. Add tracks to playlists.
- **Recent Activity:** History of played tracks/albums.

## 4. Exploration & Discovery
- **Search:** Unified search for Tracks, Albums, Artists, and Playlists.
- **New Releases:** Browse new albums and singles.
- **Top Charts:** View Tidal top charts.
- **Mixes & Radio:** Start artist/track radio stations.

## 5. User Interface (GUI)
- **Responsive Layout:** Adaptive design for desktop use.
- **Now Playing Screen:** Large album art, track progress, lyrics (if available), queue management.
- **Grid/List Views:** Toggle between grid and list views for albums/playlists.
- **Themes:** Dark/Light mode support, custom accent colors.
- **Keyboard Shortcuts:** Global media keys support.

## 6. System Integration (Linux)
- **MPRIS Support:** Integration with Linux desktop environments (GNOME, KDE, etc.) for media controls and lock screen widgets.
- **Notifications:** Desktop notifications on track change (Album Art + Metadata).
- **Tray Icon:** Minimize to system tray with quick controls.

## 7. Performance & Settings
- **Audio Quality:** Select streaming quality (Normal, High, HiFi, Master).
- **Cache Management:** Disk cache settings to reduce bandwidth usage.
- **Network:** Proxy support, offline mode toggles.

## 8. Development & Debugging
- **Logs:** Verbose logging for debugging API/Audio issues.
- **Crash Reporting:** Optional crash reporting mechanism.
