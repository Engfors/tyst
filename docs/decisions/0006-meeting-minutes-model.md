# 0006 · Meeting minutes: Gemma 4 E4B through llama.cpp, long meetings split then merged

- **Status:** Proposed
- **Date:** 2026-12-06

## Context

A tester asked for minutes filled in from a template, saved instead of the full transcript. Keeping
only decisions and actions also answers the data-minimisation part of their GDPR question. SPEC 2
lists summaries and LLM post-processing as a v1 non-goal and SPEC 14 as a future idea; the owner put
template minutes in scope on 2026-12-05 as Phase 6. G7 (fully local, no telemetry) still holds: the
only new network use is a model download with consent, like the ASR models.

Options considered:

- **A. Built-in model through llama.cpp** (`llama-cpp-2` crate, GGUF from Hugging Face, pinned).
- **B. ONNX Runtime GenAI through `ort`.** One runtime, but our own generation loop and few ready models.
- **C. The user's own local server** (Ollama or LM Studio on localhost). Least code, but setup for the
  user, a third kind of network call, and one wrong URL sends a meeting to a cloud API.
- **D. No model.** Fill a template with the transcript for a company-approved AI. Does not save minutes only.

## Decision

Option A.

- **Runtime:** llama.cpp through `llama-cpp-2` in a new crate, `tyst-minutes`, so `tyst-core` stays
  ONNX-only and ADR 0001 is unchanged. Metal on Apple Silicon; CPU on Linux (Vulkan later, if measured).
  Load with `use_mmap = false` and flash attention, context 8,192.
- **Model:** Gemma 4 E4B instruct, Q4_K_M GGUF (`unsloth/gemma-4-E4B-it-GGUF` @ `bfc15c3…`, SHA-256
  `85a896a0…`, 4.98 GB, Apache-2.0), pinned in `models/models.toml` as an optional download fetched only
  when the user turns minutes on. Thinking off, temperature 0.2.
- **Pipeline:** runs after the meeting stops, with the ASR models unloaded first. A transcript up to about
  1,500 words goes in one pass. A longer one is split at turn boundaries into parts of about 1,500 words;
  the model takes notes per part (decisions, actions with who, what and when, changed dates), then fills
  the template from the notes.
- **Templates:** Markdown files in the config folder, with placeholders the app fills (`{{title}}`,
  `{{date}}`, `{{start}}`, `{{duration}}`) and an HTML comment per section telling the model what goes
  there. The app checks that every template heading is still present. One Swedish and one English
  default ship.
- **Saving:** a setting chooses transcript only (default, today's behaviour), transcript and minutes, or
  minutes only. Minutes are shown for review and editing before they are saved. "Minutes only" deletes
  the transcript and the journal only after the user accepts the minutes; if generation fails, the
  transcript is kept.

## Consequences

- A second native dependency (llama.cpp, MIT, vendored by `llama-cpp-sys-2`; needs CMake and a C++
  compiler, which the AEC build already needs). Longer CI builds; THIRD_PARTY_NOTICES gains llama.cpp
  and the Gemma 4 attribution.
- About 5 GB more on disk when minutes are on, and about 6 GB of RAM while minutes are written (the ASR
  models are unloaded first). Machines with 8 GB of RAM are marginal; the setting should say so.
- Minutes take time after the meeting: on the owner's Ryzen 7 7800X3D, CPU only, about 30 s for a
  30-minute meeting and about 3 minutes for 2 hours. The UI needs a progress state and must not block a
  new meeting.
- Every model in the test made meaning errors. The review step is required, and minutes are never the
  only copy of a meeting until the user has read them.
- Splitting recovers items a single pass loses on long meetings, but the notes step still turns past
  events into to-dos and adds duplicates. Phase 6 should move the notes step to structured output
  (one record per item with who, what, when and whether it is already done) and merge in code.
- The test meetings are made up and clean. Phase 6 acceptance re-checks quality on the owner's real
  Tyst transcripts.

## Evidence

[docs/eval/minutes/](../eval/minutes/) (scripts and meetings in [eval/minutes/](../../eval/minutes/)).
Short meetings (three, 584 to 765 words): Gemma 4 E4B found 11 of 11 decisions and 14 of 14 actions;
Qwen3.5 9B 10 and 12; Qwen3.5 4B 8 and 13, with one inverted meaning. 2-hour meeting (about 9,300
tokens) in one pass: 11 to 16 of 25 items for every model; Gemma with splitting 23 to 24 of 25. Peak RSS
for Gemma: 9.1 GB with defaults, 5.9 GB without mmap at context 8,192.
