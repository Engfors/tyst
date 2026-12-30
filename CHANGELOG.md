# Changelog

All notable changes to Tyst. Versions follow [Semantic Versioning](https://semver.org/). The section
for a version is the text of its GitHub release and of the update notice in Settings › Updates.

## Unreleased

Changes
- On Linux, Others can now hear only the meeting apps listed in Settings › Meetings, as on macOS,
  so music, videos and notification sounds stay out of the transcript. Tyst links the listed
  apps' PipeWire playback streams to its own recording, and picks up apps that start playing
  while it records. Echo cancellation still uses everything the computer plays, so music from
  the speakers is kept out of your microphone too. `tyst-cli meeting --system --only-apps
  teams,firefox` does the same from the command line.

Security
- zbus 5.19.2 and zvariant 5.15.2 (RUSTSEC-2026-0724, RUSTSEC-2026-0740, RUSTSEC-2026-0741):
  messages on the D-Bus session bus that Tyst talks to (portals, KWin) could cut it off from the
  bus, exhaust memory or panic.
- tao 0.37.2 (RUSTSEC-2026-0717): a null pointer dereference when no X11 display can be opened.
- field-offset 0.3.8. Upstream yanked 0.3.6.

## 0.2.4 - 2026-12-07

Changes
- The macOS DMG is signed with an Apple Developer ID and notarized by Apple, so macOS opens it
  without "Open Anyway" or `xattr`. Because the signature changed, macOS asks once more for the
  microphone, system audio and Accessibility. Under System Settings › Privacy & Security ›
  Accessibility, remove the old Tyst entry and turn on the new one.

Security
- serde_json 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650): deserializing a `RawValue` from a map
  skipped JSON validation, and deeply nested untrusted input could overflow the stack.

## 0.2.3 - 2026-12-06

Fixes
- On Omarchy, the dictation pill and the meeting window no longer sit inside a titlebar.
  Omarchy's hyprbars plugin puts a titlebar on every floating window, and Tyst's rules float both
  windows. The Lua rules now turn that bar off (`hyprbars:no_bar`) when the plugin is
  loaded. The pill also gets `no_blur` and `no_shadow` in both the Lua and the classic
  `hyprland.conf` rules, so no blurred box shows around its transparent area. The meeting window
  keeps its blur, which its semi-transparent background needs to stay readable. The classic rules
  do not hide the hyprbars titlebar, because that config cannot skip a plugin rule when the plugin
  is not loaded.
- The `dofile` line for Tyst's Hyprland rules now belongs at the end of `~/.config/hypr/hyprland.lua`,
  after `require("default.hypr.toggles")`. Omarchy loads its titlebar plugin and the shadow rules for
  its floating workspace there, and an earlier line lets them win over Tyst's rules. If you added
  the line after `require("default.hypr.omarchy")`, move it to the end.

## 0.2.2 - 2026-12-06

Security updates since 0.2.1. No behavior changes.

Security
- rustix 1.1.6 (RUSTSEC-2026-0486). Earlier 1.x versions could mark unwritten memory as
  initialized when an extended-attribute call was given an empty buffer.
- cookie 0.18.3 (RUSTSEC-2026-0594) and url 2.5.9 (RUSTSEC-2026-0592), with form_urlencoded 1.2.3.
- pin-project-lite 0.2.19. Upstream yanked 0.2.16 to 0.2.18 because they accepted macro uses that
  could break the pinning drop guarantee, such as `project_replace` together with `PinnedDrop`.
  0.2.19 rejects them. Tyst's dependencies build unchanged with it, so the app behaves the same.

## 0.2.1 - 2026-11-07

Fixes since 0.2.0. The 0.2.0 notes below are unchanged.

Security
- The lockfile no longer uses the yanked async-executor 1.14.0 (a use-after-free in
  `Executor::drop`). zbus accepts 1.14.1, which is what is pinned now.

Fixes
- Hyprland paste no longer uses `wtype`. That shortcut exits 0 and inserts nothing into GTK 3
  fields. Tyst asks Hyprland to press Ctrl+V (Ctrl+Shift+V in a terminal) as a key-down and a
  key-up (`send_key_state` on a Lua config, `sendkeystate` on a classic config). If the dispatch
  fails, the text stays on the clipboard and the pill says so. The default terminal list includes
  Omarchy's `org.omarchy.terminal`, `org.omarchy.bash`, `org.omarchy.btop`, and `TUI.float`. A
  saved list gains whichever of those it is missing, once, on the next launch. Classes already
  there, and older defaults the user removed, stay. A class removed after that launch stays
  removed.
- Escape on the meeting name prompt asks "Discard this recording?" before deleting it. Keep is
  focused, so Enter or Escape again returns to the name field with the typed name. Saving with an
  empty name, or closing the window another way, still uses the title Meeting. A prompt left open
  from an earlier meeting cannot save or discard the one that is waiting now.

Documentation
- Shortcuts are described as Cmd+Å on macOS and Ctrl+Å on Linux. KDE's System Settings path is
  no longer written as if it applied to every Linux desktop. The in-app Hyprland shortcut
  fallback is Omarchy's `o.bind` in `~/.config/hypr/bindings.lua`. The specification, agent
  notes, and the Linux window-behavior decision match the Lua rules file (`dofile` of
  `hyprland.lua`, `hl.window_rule`) and the classic `source` of `hyprland.conf`.
- Third-party notices are generated from the lockfile. CI fails if `THIRD_PARTY_NOTICES.md`
  drifts. Building the UI checks needs Node 22.6 or newer.

Caveat
- Classic Hyprland hardware was not tested. The classic path is implemented (`sendkeystate`, and
  `bind =` in `hyprland.conf`) and documented. Unit tests cover the Lua commands
  (`hl.dsp.send_key_state`, `hyprland.lua`) and the `o.bind` hint. They are not a hardware run.

## 0.2.0 - 2026-10-31

Omarchy (Hyprland) now gets the floating meeting window and dictation pill, and custom vocabulary
can change what the model hears, not only how the text is spelled.

Features
- Omarchy / Hyprland: window rules for classic configs and for Hyprland 0.56 Lua (`hl.window_rule`),
  IPC that uses `hl.dsp.*` when classic dispatches are rejected, paste through `wtype` with
  `ydotool` as the fallback. The tray stays the existing StatusNotifierItem (quickshell on Omarchy).
  Add `dofile("~/.config/tyst/hyprland.lua")` on Omarchy, or `source = ~/.config/tyst/hyprland.conf`
  on a classic config, then reload Hyprland and restart Tyst.
- Custom vocabulary now helps recognition, not only spelling: terms, and replacements that join
  words (`terra form → Terraform`), make the model more likely to hear them as written. Swedish
  (and auto) keep phrase boosting on by default; forced English (Parakeet) does not, after the
  issue #38 `fleurs-en` term-free WER check. An on/off switch and a per-rule "listen" box remain
  in Settings › Vocabulary. Existing installs download one small file (360 KB) from there first.
- `tyst-cli bench --boost 0.25,0.5,1` scores boosted decoding next to the plain rows.

Fixes
- Finishing onboarding again after the settings could not be saved now starts meeting detection,
  the update check and idle model unload.

## 0.1.1 - 2026-10-06

The update check no longer needs a GitHub token now that the repository is public, release
signing runs only on tag builds, and fixes from the first review of 0.1.0.

Security
- The update check is anonymous now that the repository is public. The GitHub token field is gone
  from Settings › Updates, and a token saved by 0.1.0 is deleted from the keychain on first start.
- Releases are signed only from tag builds; the signing key is kept out of pull request dry runs.
- "Open transcripts folder" creates a missing transcripts folder readable by you only. A folder
  0.1.0 already created keeps its permissions; `chmod 700` it to tighten them.

Fixes
- Meeting detection, the update check and idle model unload now start as soon as onboarding
  finishes, instead of after the next restart.
- Dictation keeps a bounded audio queue, so a slow computer drops audio instead of using more and
  more memory.

## 0.1.0 - 2026-10-05

The first release: local meeting transcription and dictation in Swedish and English, including
mixed-language speech. Nothing leaves the computer except the model download and, if left on, the
daily update check.

Meetings
- Records your microphone (Me) and the system audio (Others) as two channels, shows the text live
  in a small floating window and saves a Markdown transcript when you stop.
- Echo cancellation (WebRTC AEC3) on the Me channel, so with speakers the others are not written
  twice. Turn it off in Settings › Meetings.
- Optional meeting detection: when Teams, Zoom, a browser or another listed app starts using the
  microphone, Tyst asks whether to transcribe. Off by default; it never starts on its own.
- On macOS, Others hears only the meeting apps listed in Settings › Meetings, so music or a video
  in another app stays out of the transcript. On by default; turn it off to record all system audio.
- A journal survives crashes: after an interrupted meeting, Tyst offers to recover it on the next
  start (`tyst-cli recover` does the same from the command line).

Dictation
- Hold or tap the dictation shortcut, speak, and the text is pasted where you were typing.
- A custom vocabulary with replacement rules for names and terms (Settings › Vocabulary).

Speech recognition
- Klang Pianissimo (Swedish and English) on ONNX Runtime with Silero VAD, with Parakeet v3 only when
  English is forced. Models (about 660 MB) are downloaded once and checked by SHA-256.
- Models can unload after a few idle minutes to free about 1 GB (Settings › General).

Platforms
- Linux: a signed AppImage (x86_64, glibc 2.39 or newer), tested on Arch with KDE Plasma (Wayland)
  and PipeWire.
- macOS 14.4 or newer: an ad-hoc signed DMG (Apple silicon), tested on an M1 Max. Allow it under
  Privacy & Security › Open Anyway on first start.

Also included
- `tyst-cli` (build from source) for transcribing files, live and meeting sessions without the app,
  benchmarks and models.
- An update notice in the tray and Settings › Updates. It never downloads or installs anything.
- Downloads come with SHA256SUMS signed by the Tyst release key (`tyst-release-key.asc`).
