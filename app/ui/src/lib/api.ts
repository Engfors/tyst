// Typed wrappers around the app's commands and events (app/src-tauri/src/commands.rs, state.rs).
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Channel = "me" | "others";
export type Lang = "sv" | "en";
export type LanguageMode = "auto" | "sv" | "en";
export type Phase = "idle" | "starting" | "recording" | "paused" | "stopping" | "naming";

export interface Segment {
  id: number;
  channel: Channel;
  lang: Lang;
  start_ms: number;
  text: string;
}

export interface Partial {
  channel: Channel;
  segment_id: number;
  text: string;
}

export interface Naming {
  placeholder: string;
  path_preview: string;
  seconds: number;
  /** Prompt id. Save and discard send it back so a stale dialog cannot touch a newer meeting. */
  token: number;
}

/** `meeting_save` / `meeting_discard` reject a prompt that is no longer the waiting meeting. */
export const STALE_PROMPT = "stale";

export interface Labels {
  me: string;
  others: string;
}

export interface Snapshot {
  phase: Phase;
  elapsed_ms: number;
  language: LanguageMode;
  labels: Labels;
  compact: boolean;
  segments: Segment[];
  partials: Partial[];
  naming: Naming | null;
  warning: string | null;
  channels: Channel[];
}

export type MeetingEvent =
  | ({ type: "state" } & Snapshot)
  | ({ type: "partial" } & Partial)
  | ({ type: "final" } & Segment)
  | { type: "dropped"; channel: Channel; segment_id: number }
  | { type: "level"; channel: Channel; rms: number }
  | { type: "warning"; message: string }
  | { type: "saved"; path: string };

export interface WindowGeometry {
  x: number;
  y: number;
  width: number;
  height: number;
}

export type DictationPhase =
  | "idle"
  | "starting"
  | "listening"
  | "finishing"
  | "preview"
  | "redecoding"
  | "pasting"
  | "pasted"
  | "message"
  | "prompt";

export type Trigger = "hybrid" | "toggle" | "hold";
export type PasteMode = "preview" | "direct";

export interface PillState {
  phase: DictationPhase;
  text: string;
  partial: string;
  language: LanguageMode;
  paste_mode: PasteMode;
  message: string | null;
  terminal: boolean;
  platform: string;
  languages: LanguageMode[];
  /** The dictation shortcut as the desktop shows it; pressing it in the preview records more. */
  shortcut: string | null;
  meeting_shortcut: string | null;
}

export type PillEvent =
  | ({ type: "state" } & PillState)
  | { type: "text"; text: string; partial: string }
  | { type: "level"; rms: number };

export interface DictationSettings {
  enabled: boolean;
  trigger: Trigger;
  paste_mode: PasteMode;
  restore_clipboard: boolean;
  terminal_classes: string[];
  /** Set once saved lists have received the Omarchy terminal classes. */
  omarchy_terminals_merged: boolean;
  language: LanguageMode;
  last_lang: Lang;
  shortcut: string;
  meeting_shortcut: string;
  keyboard_access: boolean;
}

export interface DictationInfo {
  shortcuts: { bound: [string, string][]; error: string | null; pending: boolean };
  keyboard_granted: boolean;
  english_model: boolean;
}

export interface Config {
  onboarded: boolean;
  transcripts_dir: string | null;
  models_dir: string | null;
  language: LanguageMode;
  labels: Labels;
  launch_at_login: boolean;
  threads: number;
  models_idle_minutes: number;
  meetings: {
    system_audio: boolean;
    only_meeting_apps: boolean;
    echo_cancellation: boolean;
    show_window_on_start: boolean;
    compact: boolean;
    name_prompt_seconds: number;
    detect: boolean;
    detect_apps: string[];
    window: Record<string, WindowGeometry>;
  };
  dictation: DictationSettings;
  updates: { check: boolean; github_token: boolean };
}

export interface Release {
  version: string;
  tag: string;
  url: string;
  notes: string;
  published_at: string | null;
}

export interface UpdateView {
  current: string;
  enabled: boolean;
  checking: boolean;
  last_checked: string | null;
  latest: Release | null;
  available: boolean;
  error: string | null;
}

export interface ConfigView {
  config: Config;
  config_dir: string;
  default_transcripts_dir: string;
  default_models_dir: string;
  system_audio_supported: boolean;
  detect_supported: boolean;
  app_filter_supported: boolean;
  version: string;
  platform: string;
  /** `kde`, `hyprland` or `other`. */
  compositor: string;
  /** Hyprland `bind` lines, when the shortcut portal does not bind a key. */
  hyprland_binds: string | null;
}

export interface ModelRow {
  id: string;
  kind: string;
  version: string;
  license: string;
  size_mb: number;
  status: "installed" | "missing" | "partial" | "broken";
  optional: boolean;
}

export type ModelsEvent =
  | { type: "progress"; file: string; done: number; total: number; note: string }
  | { type: "done" }
  | { type: "failed"; message: string };

export interface Replacement {
  from: string;
  to: string;
  /** Boost `to` in the decoder; unset means `joins_words`. */
  boost?: boolean;
  /** Set by the backend: whether the rule only joins words, the default for `boost`. */
  joins_words?: boolean;
}

export interface Vocabulary {
  /** Phrase boosting in the decoder. */
  boost: boolean;
  terms: string[];
  replacements: Replacement[];
}

/** Longest term or replacement side (`MAX_PHRASE_CHARS` in tyst-core). */
export const MAX_PHRASE_CHARS = 200;

export const api = {
  appState: () => invoke<Snapshot>("app_state"),
  start: () => invoke<void>("meeting_start"),
  stop: () => invoke<void>("meeting_stop"),
  togglePause: () => invoke<void>("meeting_toggle_pause"),
  setLanguage: (language: LanguageMode) => invoke<void>("meeting_set_language", { language }),
  preview: (title: string | null) => invoke<string | null>("meeting_preview", { title }),
  save: (title: string | null, token: number) => invoke<string>("meeting_save", { title, token }),
  discard: (token: number) => invoke<void>("meeting_discard", { token }),
  hide: () => invoke<void>("meeting_window_hide"),
  compact: (compact: boolean) => invoke<void>("meeting_window_compact", { compact }),
  giveBackFocus: () => invoke<void>("meeting_window_give_back_focus"),
  openPath: (path: string) => invoke<void>("open_path", { path }),
  revealPath: (path: string) => invoke<void>("reveal_path", { path }),
  openTranscripts: () => invoke<void>("open_transcripts_folder"),
  openNotices: () => invoke<void>("open_notices"),
  configGet: () => invoke<ConfigView>("config_get"),
  configSet: (config: Config) => invoke<void>("config_set", { config }),
  pickFolder: (current: string | null) => invoke<string | null>("pick_folder", { current }),
  modelsStatus: () => invoke<ModelRow[]>("models_status"),
  modelsFetch: (ids: string[]) => invoke<void>("models_fetch", { ids }),
  modelsCancel: () => invoke<void>("models_cancel"),
  modelsVerify: (full: boolean) => invoke<string[]>("models_verify", { full }),
  modelsInstalled: () => invoke<boolean>("models_installed"),
  vocabularyGet: () => invoke<Vocabulary>("vocabulary_get"),
  vocabularySet: (vocabulary: Vocabulary) => invoke<Vocabulary>("vocabulary_set", { vocabulary }),
  vocabularyImport: () => invoke<Vocabulary | null>("vocabulary_import"),
  vocabularyExport: () => invoke<string | null>("vocabulary_export"),
  vocabularyBoostReady: () => invoke<boolean>("vocabulary_boost_ready"),
  audioTest: (channel: Channel, seconds = 4) =>
    invoke<{ peak: number; text: string }>("audio_test", { channel, seconds }),
  onboardingFinish: () => invoke<void>("onboarding_finish"),
  showSettings: (tab: string | null) => invoke<void>("show_settings", { tab }),
  installWindowRule: () => invoke<void>("install_window_rule"),
  dictationState: () => invoke<PillState | null>("dictation_state"),
  dictationToggle: () => invoke<void>("dictation_toggle"),
  dictationStop: () => invoke<void>("dictation_stop"),
  dictationCancel: () => invoke<void>("dictation_cancel"),
  dictationPaste: (text: string | null) => invoke<void>("dictation_paste", { text }),
  dictationEdit: (text: string) => invoke<void>("dictation_edit", { text }),
  dictationCopy: (text: string) => invoke<void>("dictation_copy", { text }),
  dictationDiscard: () => invoke<void>("dictation_discard"),
  dictationCycleLanguage: () => invoke<void>("dictation_cycle_language"),
  dictationInfo: () => invoke<DictationInfo>("dictation_info"),
  dictationSetupShortcuts: () => invoke<void>("dictation_setup_shortcuts"),
  dictationSetupKeyboard: () => invoke<void>("dictation_setup_keyboard"),
  openAccessibilitySettings: () => invoke<void>("open_accessibility_settings"),
  meetingPromptAnswer: (start: boolean) => invoke<void>("meeting_prompt_answer", { start }),
  updatesState: () => invoke<UpdateView>("updates_state"),
  updatesCheck: () => invoke<UpdateView>("updates_check"),
  updatesOpenRelease: () => invoke<void>("updates_open_release"),
};

export function onUpdates(cb: (v: UpdateView) => void): Promise<UnlistenFn> {
  return listen<UpdateView>("tyst://updates", (e) => cb(e.payload));
}

export function onDictation(cb: (e: PillEvent) => void): Promise<UnlistenFn> {
  return listen<PillEvent>("tyst://dictation", (e) => cb(e.payload));
}

export function onMeeting(cb: (e: MeetingEvent) => void): Promise<UnlistenFn> {
  return listen<MeetingEvent>("tyst://meeting", (e) => cb(e.payload));
}

export function onModels(cb: (e: ModelsEvent) => void): Promise<UnlistenFn> {
  return listen<ModelsEvent>("tyst://models", (e) => cb(e.payload));
}

export function errorText(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : JSON.stringify(e);
}

export function formatElapsed(ms: number): string {
  const s = Math.floor(ms / 1000);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  const mm = String(m).padStart(h ? 2 : 1, "0");
  return `${h ? `${h}:` : ""}${mm}:${String(sec).padStart(2, "0")}`;
}
