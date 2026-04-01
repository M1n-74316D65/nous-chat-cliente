# Nous Chat Desktop

A lightweight desktop wrapper for [Nous Chat](https://chat.nousresearch.com/) built with Tauri v2.

## Features

- **Global Hotkey**: Press `Option+Space` (macOS) or `Alt+Space` (Windows/Linux) to toggle the window from anywhere
- **System Tray**: Runs in the background via menu bar (macOS) or system tray (Windows/Linux)
- **Auto-updater**: Automatically checks for and installs updates from GitHub releases
- **Cross-platform**: Native support for macOS, Windows, and Linux
- **Lightweight**: Minimal resource usage with native WebView

## Installation

### macOS

1. Download `Nous Chat_x.x.x_universal.dmg` from [Releases](../../releases)
2. Open the DMG and drag "Nous Chat" to Applications
3. Launch from Applications or Spotlight

**Note**: On first launch, you may need to right-click and select "Open" to bypass Gatekeeper.

### Windows

1. Download `Nous Chat_x.x.x_x64-setup.exe` or `Nous Chat_x.x.x_x64.msi` from [Releases](../../releases)
2. Run the installer
3. Launch from Start Menu or Desktop shortcut

### Linux

**Option 1: .deb (Ubuntu/Debian)**
```bash
sudo dpkg -i nous-chat_x.x.x_amd64.deb
sudo apt-get install -f  # Fix dependencies if needed
```

**Option 2: AppImage (Universal)**
```bash
chmod +x Nous-Chat-x.x.x.AppImage
./Nous-Chat-x.x.x.AppImage
```

## Usage

### Global Hotkey
- **macOS**: `Option+Space`
- **Windows/Linux**: `Alt+Space`

Press once to show, press again to hide.

### System Tray
- **macOS**: Click the icon in the menu bar
- **Windows/Linux**: Click the icon in the system tray

### Window Controls
- **Close button**: Hides to tray (doesn't quit)
- **Minimize**: Minimizes to dock/taskbar
- **Menu bar**: Right-click for options (Show, Check Updates, Quit)

## Building from Source

### Prerequisites

- [Bun](https://bun.sh/) 1.0+
- [Rust](https://rustup.rs/) 1.70+
- [Tauri CLI](https://v2.tauri.app/start/prerequisites/)

### Setup

```bash
# Clone repository
git clone <repo-url>
cd nous-chat-tauri

# Install dependencies
bun install

# Run in development mode
bun run tauri:dev

# Build for production
bun run tauri:build
```

### Platform-specific builds

```bash
# macOS Universal Binary
bun run tauri:build -- --target universal-apple-darwin

# Windows
bun run tauri:build -- --target x86_64-pc-windows-msvc

# Linux
bun run tauri:build -- --target x86_64-unknown-linux-gnu
```

## Development

The app uses Tauri v2 with the following plugins:
- `tauri-plugin-global-shortcut` - Global hotkey support
- `tauri-plugin-notification` - Native notifications
- `tauri-plugin-updater` - Auto-updater
- `tauri-plugin-window-state` - Window position persistence

### Project Structure

```
nous-chat-tauri/
├── src-tauri/
│   ├── src/
│   │   ├── lib.rs        # Main entry and commands
│   │   ├── tray.rs       # System tray/menu bar logic
│   │   └── hotkey.rs     # Global hotkey utilities
│   ├── capabilities/     # Permission configuration
│   ├── icons/           # App icons
│   ├── Cargo.toml       # Rust dependencies
│   └── tauri.conf.json  # Tauri configuration
├── package.json         # Node dependencies
├── vite.config.ts       # Vite configuration
└── index.html          # Frontend entry
```

## Troubleshooting

### macOS: "App is damaged" error

Run this in Terminal:
```bash
xattr -cr /Applications/Nous\ Chat.app
```

### Windows: SmartScreen warning

Click "More info" → "Run anyway" (the app is not signed yet).

### Linux: Missing dependencies

**Ubuntu/Debian:**
```bash
sudo apt-get install libgtk-3-dev libwebkit2gtk-4.1-dev
```

**Fedora:**
```bash
sudo dnf install gtk3-devel webkit2gtk3-devel
```

### Global hotkey not working

- Ensure no other app is using Option+Space/Alt+Space
- On Linux, some window managers may intercept Alt+Space
- Check Accessibility permissions on macOS

## License

MIT © Nous Research
