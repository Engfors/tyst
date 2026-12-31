# Minutes model test, 2026-12-05/06

Evidence for [ADR 0006](../../decisions/0006-meeting-minutes-model.md). Inputs and scripts:
[eval/minutes/](../../../eval/minutes/). Outputs: `cloud/` (one file per model and meeting, `.json` = timings),
`arch-timings.jsonl` (owner's machine).

Setup: llama-cpp-python 0.3.38, Q4_K_M, temperature 0.2, thinking off, one run per model and meeting.
Swedish template for m1, m2 and m4, English for m3. Scored by hand against `eval/minutes/meetings/gold.md`
(an item counts when who, what and when match; an error is a wrong person, a changed date, an inverted
meaning or something not said).

## Quality (cloud run)

| Model (licence) | Download | Short meetings: decisions (of 11) | Short meetings: actions (of 14) | 2-hour, one pass: items (of 25) | Meaning errors |
| --- | --- | --- | --- | --- | --- |
| Gemma 4 E4B (Apache-2.0) | 5.0 GB | 11 | 14 | 13 | 3, all minor |
| Qwen3.5 9B (Apache-2.0) | 5.7 GB | 10 | 12 | 16 | 3 |
| Qwen3.5 4B (Apache-2.0) | 2.7 GB | 8 | 13 | 11 | 5, one inverted meaning |
| Gemma 4 E4B, split into 4 parts | 5.0 GB | | | 24 | 2, plus small talk listed as actions |
| Gemma 4 E4B, split, tuned prompt | 5.0 GB | | | 23 | 3; small talk gone |

Errors seen: Qwen3.5 4B wrote that test debug logs should be kept (the meeting decided to stop storing them);
models guessed names for "Others"; split runs turned a past fix ("on Monday I created a pull request") into a
to-do, and the tuned run added an invented trial period and a duplicate of an action handed to "Others".

## Speed

| Model | Owner, Ryzen 7 7800X3D, CPU only: short meeting | Owner: 2-hour, one pass | Owner: 2-hour, split | Cloud, 4 vCPU: 2-hour, one pass | Cloud: 2-hour, split |
| --- | --- | --- | --- | --- | --- |
| Gemma 4 E4B | 22-34 s | 1.9 min | 2.9 min | 5.1 min | 9.8-10.6 min |
| Qwen3.5 4B | 18-33 s | 1.8 min | | 5.4 min | |
| Qwen3.5 9B | 40-60 s | 3.1 min | | 8.3 min | |

Mac (Metal) not measured yet.

## Memory (cloud, Gemma 4 E4B)

| Setting | Peak RSS |
| --- | --- |
| Default (mmap), context 16,384, 2-hour meeting in one pass | 9.1 GB |
| Default (mmap), only loaded | 7.9 GB |
| `use_mmap=false`, flash attention, context 8,192, 8,000 tokens evaluated | 5.9 GB |
| Qwen3.5 4B, mmap, flash attention, context 8,192 | 5.8 GB |

With mmap the CPU backend keeps both the mapped file and its repacked weights resident; loading without mmap
avoids the double copy.

## Limits

The meetings are made up and clean (no speech recognition errors), written for this test. One run per model.
Treat the numbers as a ranking, not a quality guarantee; re-check with real Tyst transcripts in Phase 6.
