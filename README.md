# MyDeck

Turn an Android tablet or phone into a button deck for your Windows PC.

- Media, volume and Spotify controls
- Open apps, files and links; keyboard shortcuts
- Discord and OBS buttons
- Photos or GIFs on buttons, press sound and vibration
- Swipeable pages: buttons, flip clock, photo frame
- Finds your PC automatically on Wi-Fi

## Quick install (no building)

Download both files from the [latest release](https://github.com/rAdefing/mydeck/releases/latest).

1. **PC:** run `MyDeck-Setup.exe`, keep "Show my PIN" ticked, and allow **private networks** if the firewall asks.
2. **Android:** install `MyDeck.apk`, allowing installs from that source if asked.
3. Put both on the same Wi-Fi, open the app and enter the PIN.

The APK needs Android 7.0+ on a 64-bit ARM device. Windows may warn about the installer because it is not code-signed.

The steps below are only for building from source.

## You need

- Windows 10 or 11 PC
- Android 7.0+ device on the same Wi-Fi
- [Git](https://git-scm.com) and [Rust](https://rustup.rs)

## 1. Download

```powershell
git clone https://github.com/rAdefing/mydeck.git
cd mydeck
```

## 2. Set up the PC

```powershell
cd pc
cargo build --release
$dir = "$env:LOCALAPPDATA\MyDeck"
New-Item -ItemType Directory -Force $dir
Copy-Item target\release\mydeck.exe $dir
Start-Process "$dir\mydeck.exe" -WorkingDirectory $dir
Start-Sleep 2
Get-Content "$dir\pin.txt"
cd ..
```

Note the PIN. If Windows Firewall asks, allow **private networks** only.

Start MyDeck with Windows:

```powershell
$dir = "$env:LOCALAPPDATA\MyDeck"
$s = (New-Object -ComObject WScript.Shell).CreateShortcut("$([Environment]::GetFolderPath('Startup'))\MyDeck.lnk")
$s.TargetPath = "$dir\mydeck.exe"
$s.WorkingDirectory = $dir
$s.Save()
```

## 3. Build the Android app

1. Install [Android Studio](https://developer.android.com/studio). In SDK Manager, add an SDK Platform, Build-Tools, Platform-Tools, Command-line Tools and NDK.
2. Set up `JAVA_HOME`, `ANDROID_HOME` and `NDK_HOME` using the [Tauri prerequisites guide](https://tauri.app/start/prerequisites/).
3. Run:

```powershell
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
cargo install tauri-cli --version "^2"
cd tablet
cargo tauri android build --apk
```

4. Copy the APK from `src-tauri\gen\android\app\build\outputs\apk\universal\release` to your device and install it.
5. Open it and enter the PIN.

## 4. Optional: deck in a Windows window

Useful on a second display, such as one made with [spacedesk](https://www.spacedesk.net). Finish step 2 first.

```powershell
cd mydeck-window
cargo build --release
Copy-Item target\release\mydeck-window.exe "$env:LOCALAPPDATA\MyDeck"
```

Open `mydeck-window.exe` from that folder.

## Using it

- **Swipe** to change pages.
- **Edit**, then tap a button to set its name, image, press action and hold action.
- **Edit > Manage pages** to add, delete or reorder pages and change the grid size.

### Discord and OBS

These buttons send key combinations. Record each one in Discord (**Settings > Keybinds**) or OBS (**Settings > Hotkeys**) by tapping the button while it records.

## Problems

| Problem | Fix |
|---|---|
| App keeps searching | Check MyDeck is running, both devices are on the same Wi-Fi, VPN is off and the firewall allows it |
| Wrong PIN | Check `pin.txt`, then reopen the app |
| Spotify buttons fail | Use the desktop Spotify app and play something first |

## Security

The connection is not encrypted, and the PIN allows opening programs on your PC. Use it only on a Wi-Fi network you trust.
