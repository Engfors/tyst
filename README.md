# Tyst

Local, privacy-first meeting transcription and dictation for macOS and Linux. Swedish and English,
including mixed-language meetings. Nothing leaves the device: Tyst only goes online when you ask it
to download the speech models and, if you leave update checks on, to ask GitHub for the latest
version.

Status: **v0.2.3** (see [CHANGELOG.md](CHANGELOG.md)). All phases are accepted on
Linux, tested on Arch (KDE Plasma, Wayland, PipeWire); the Apple silicon build was tested on an M1 Max
([what was run](docs/phase5-report.md#9-macos-acceptance-m1-max-2026-10-05)). See [SPEC.md](SPEC.md)
for the specification and the phase reports: [5](docs/phase5-report.md) (echo cancellation, meeting
detection, updates, releases), [4](docs/phase4-report.md) (AppImage), [3](docs/phase3-report.md) (dictation),
[2](docs/phase2-report.md) (meeting app), [1](docs/phase1-report.md) (pipeline measurements) and
[0](docs/phase0-report.md) (model evaluation).

| Meeting window | Settings › Meetings |
| --- | --- |
| ![The floating meeting window with Me and Others lines in Swedish and English](docs/screenshots/meeting.png) | ![Settings, Meetings tab with echo cancellation and meeting detection](docs/screenshots/settings.png) |

![The dictation pill asking whether to transcribe when Firefox starts using the microphone](docs/screenshots/detect-prompt.png)

## Build dependencies

Rust 1.90 or newer, Node 22.6 or newer, a C/C++ toolchain (`g++` and `libstdc++`, or Xcode's command line tools
on macOS), `meson` and `ninja` (they build WebRTC's echo canceller) and `clang`. Node 22.6 is the
minimum because `npm run check` in `app/ui` runs the UI tests with `node --experimental-strip-types`.
CI installs Node 22, which is that line or newer.

- **Arch:** `sudo pacman -S --needed base-devel clang meson ninja alsa-lib pipewire webkit2gtk-4.1 libayatana-appindicator librsvg xdotool`
- **Ubuntu 24.04:** `sudo apt install build-essential clang meson ninja-build libasound2-dev libpipewire-0.3-dev libspa-0.2-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev`
- **macOS 14.4+:** `xcode-select --install && brew install meson ninja`

`cargo build -p tyst-cli --no-default-features` builds the CLI without audio capture, and
`--no-default-features` on `tyst-runtime` also leaves out echo cancellation (no meson needed).

## Try it

```sh
cargo build --release -p tyst-cli
./target/release/tyst-cli models fetch          # Klang Pianissimo int8 + Silero VAD, verified by SHA-256
./target/release/tyst-cli transcribe meeting.wav --out-dir ~/Transcripts --title "Weekly sync"
./target/release/tyst-cli live --mic            # live partials and finals; Enter stops and prints latency/CPU
./target/release/tyst-cli meeting --mic --system # two-channel meeting without the UI, echo cancelled
./target/release/tyst-cli dictate --mic          # dictation without the pill: Enter starts and stops
./target/release/tyst-cli echo-cancel --mic me.wav --system others.wav --out me-clean.wav
./target/release/tyst-cli check-update           # asks GitHub for the latest release
```

## Meeting app

```sh
cd app/ui && npm ci && npm run tauri build -- --no-bundle   # or `npm run tauri dev`
../../target/release/tyst                                    # tray icon; onboarding on first run
../../target/release/tyst --toggle-meeting                   # start/stop from a shortcut
```

The app records your microphone (Me) and system audio (Others) as two pipelines, shows a floating
meeting window that never takes focus, and saves Markdown when you stop. On Linux it captures through
PipeWire. `tyst-cli meeting --mic --system` runs the same session without the UI.

- **Echo cancellation** (on by default, Settings › Meetings): when the others come out of your
  speakers, your microphone hears them too. Tyst removes that echo from the Me channel with WebRTC's
  AEC3, using the system audio as the reference, so their words are not written twice. Headphones
  still give the cleanest Me channel.
- **Dictation**: hold or tap the dictation shortcut (Cmd+Å on macOS; Ctrl+Å on Linux by default),
  speak, and the text is pasted where you were typing. The meeting shortcut defaults to
  Cmd+Shift+Å on macOS and Ctrl+Shift+Å on Linux. KDE lists the keys under System Settings ›
  Keyboard › Shortcuts › Tyst. That path is KDE's; Hyprland asks in the GlobalShortcuts dialog,
  and the Omarchy section below is the fallback when that dialog does not bind a key.
- **Meeting detection** (off by default, Settings › Meetings): when Teams, Zoom, a browser or
  another app from your list starts using the microphone, Tyst asks whether to transcribe. It never
  starts on its own.
- **Updates** (Settings › Updates): once a day Tyst asks GitHub whether there is a newer release and
  shows it in the tray and in Settings. It never downloads or installs anything.
- **Models in memory** (Settings › General): unload the models after a few idle minutes to free
  about 1 GB; they load again when you next start.

### AppImage (Linux)

Download `Tyst_<version>_amd64.AppImage` from the [releases](https://github.com/Engfors/tyst/releases)
and check it against the signed checksums:

```sh
gpg --import tyst-release-key.asc
# Fails unless SHA256SUMS is signed by the Tyst release key, whatever the key file says it is.
gpg --status-fd 1 --verify SHA256SUMS.asc SHA256SUMS 2>/dev/null \
  | grep -q '^\[GNUPG:\] VALIDSIG 6603C03926348BD98CE768DEE35BFE2B59ECA014 ' \
  && sha256sum --check --ignore-missing SHA256SUMS
install -Dm755 Tyst_*_amd64.AppImage ~/.local/share/AppImage/Tyst.AppImage
~/.local/share/AppImage/Tyst.AppImage
```

The AppImage also carries an embedded GPG signature and update information
(`gh-releases-zsync`), so AppImageUpdate and similar tools can find newer releases. To build one
yourself:

```sh
packaging/linux/fetch-tools.sh      # linuxdeploy, AppRun and appimagetool at pinned, hash-checked versions
(cd app/ui && npm ci && CARGO_PROFILE_RELEASE_STRIP=debuginfo NO_STRIP=true npm run tauri build -- --bundles appimage)
packaging/linux/finish-appimage.sh target/release/bundle/appimage/Tyst_*_amd64.AppImage
packaging/linux/smoke-test-appimage.sh target/release/bundle/appimage/Tyst_*_amd64.AppImage
```

CI builds the same AppImage on Ubuntu 24.04 for every change (artifact `tyst-appimage`, unsigned).
A tag `vX.Y.Z` runs `.github/workflows/release.yml`, which builds the AppImage and the macOS app and
DMG, signs them and opens a draft release with the `CHANGELOG.md` section for that version as its
text. `NO_STRIP=true` is needed on Arch, whose libraries use ELF sections linuxdeploy's `strip`
does not know. The AppImage needs glibc 2.39 or newer with a matching `libstdc++` (Arch is fine;
Ubuntu 22.04 and Debian 12 are too old) and `fusermount3` (`fuse3`).
Models are not bundled.

### macOS

The release DMG is signed with an Apple Developer ID and notarized, so it opens like any other
downloaded app: drag Tyst to Applications and start it. It needs macOS 14.4 or newer for system
audio. Releases before 0.2.4 were ad-hoc signed; after moving from one of those, macOS asks for
the microphone, system audio and Accessibility again (in System Settings › Privacy & Security,
remove the old Tyst entry under Accessibility and add the new one).

### Omarchy (Hyprland)

Tyst talks to Hyprland over its IPC socket (the same data as `hyprctl activewindow`) for the
active window, paste-back, the dictation pill and the meeting window's position. On Hyprland
0.56 with a Lua config (current Omarchy), dispatches use `hl.dsp.*`. Older classic configs
still get `focuswindow` and `movewindowpixel`; if those are rejected as Lua, Tyst switches.

Tyst writes two rule files and does not edit your Hyprland config:

- `~/.config/tyst/hyprland.lua` (`hl.window_rule`, Hyprland 0.56). Omarchy's `o.window` is a
  helper around the same rules; this file does not call it, so it loads without `o`. Add this
  at the end of `~/.config/hypr/hyprland.lua`, after `require("default.hypr.toggles")`. Omarchy
  loads its titlebar plugin and floating-workspace rules there, and Tyst's rules must come later:

```lua
dofile((os.getenv("XDG_CONFIG_HOME") or (os.getenv("HOME") .. "/.config")) .. "/tyst/hyprland.lua")
```

- `~/.config/tyst/hyprland.conf` for a classic config (Hyprland 0.53+, `windowrule` with
  `match:title`). `source =` is invalid in a Lua-only config.

```
source = ~/.config/tyst/hyprland.conf
```

Reload Hyprland and restart Tyst so the windows map under the rules. Rules match class
`tyst` and the window title. `no_initial_focus` keeps a newly shown window from taking the
keyboard. The "Name this meeting" field can still be focused. The pill is placed at the
bottom centre of the focused monitor.

Paste asks Hyprland to press Ctrl+V (Ctrl+Shift+V in a terminal), the same split as Omarchy's
universal paste: key down, then key up, so the modifier is not left stuck. `wtype` is not used
there. Its Ctrl+V exits 0 and inserts nothing into GTK 3 fields. If Hyprland does not accept the
shortcut, the text stays on the clipboard and the pill says so. The previous clipboard text is
restored the same way as on KDE when the shortcut was sent. Shortcuts use the
GlobalShortcuts portal. If that does not bind a key, a classic config uses:

```
bind = CTRL, aring, exec, tyst --dictate
bind = CTRL SHIFT, aring, exec, tyst --toggle-meeting
```

On Omarchy's Lua config the same fallback is:

```lua
o.bind("CTRL + aring", "Dictate", "tyst --dictate")
o.bind("CTRL + SHIFT + aring", "Meeting", "tyst --toggle-meeting")
```

Use the real path to the binary when `tyst` is not on `PATH`. The tray icon is a
StatusNotifierItem. On Omarchy the tray host is quickshell. The AppImage needs FUSE 3:
`sudo pacman -S fuse3`.

### Troubleshooting (Linux)

- **Blank, flickering or crashing windows on NVIDIA.** Tyst already turns off WebKitGTK's DMA-BUF
  renderer, which fixes the usual "Error 71 (Protocol error)" crash on Wayland. If the windows still
  render blank or flicker, start it with explicit sync disabled:
  `__NV_DISABLE_EXPLICIT_SYNC=1 ~/.local/share/AppImage/Tyst.AppImage`.
- **Your own voice is missing or choppy in the Me channel while others talk.** Echo cancellation
  can mistake double talk for echo on some speaker setups. Turn it off in Settings › Meetings, or
  use headphones.
- **"Keychain" errors in the log.** The paste permission is kept in the Secret Service (KWallet or
  GNOME Keyring). Without one, paste asks for keyboard access again at each start. The update check
  needs no token.

Models live outside the repo: `~/Library/Application Support/Tyst/models` on macOS,
`~/.local/share/tyst/models` on Linux, or `$TYST_MODELS`. After downloading, `models fetch` also writes
`encoder-model.banded.int8.onnx`: the same Pianissimo encoder with its local attention computed without
256-frame block padding (same outputs, much less work for short segments; `tyst_core::encoder_rewrite`).

Model files are checked against their pinned SHA-256 when they are downloaded, and hashed again when
a file's size or modification time changes. A normal start compares only those, not the full hash;
`tyst-cli models verify --full` hashes every file again. This catches corrupt or partial downloads,
not another program running as you that rewrites the files.

## License and attribution

Tyst is licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

- [Klang Pianissimo](https://huggingface.co/KlangAI/pianissimo-sv) © Klang AI AB, CC BY 4.0. Tyst runs
  a locally rewritten copy of its int8 encoder (attention graph only; weights unchanged).
- NVIDIA Parakeet TDT 0.6B v3 © NVIDIA, CC BY 4.0 (only for forced English).
- Silero VAD, MIT. ONNX Runtime, MIT. WebRTC audio processing, BSD-3-Clause.
- `crates/tyst-core/proto/onnx.proto` from [ONNX](https://github.com/onnx/onnx) v1.17.0, Apache-2.0.

[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) has every license, including those of the Rust
crates (regenerate with `packaging/notices/generate.sh`); the app ships it under Settings › About.
