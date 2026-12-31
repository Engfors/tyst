# Meeting minutes eval (Phase 6 spike, ADR 0006)

Scripts that fill a minutes template from a Tyst transcript with a local GGUF model through
llama-cpp-python, so candidate models can be compared before any app code. Results and scoring:
[docs/eval/minutes/](../../docs/eval/minutes/).

- `meetings/`: four made-up meetings in Tyst's Markdown format, and `gold.md`, the answer key
  (decisions and actions each set of minutes must contain, and the traps). `m4-long-mixed.md` is
  about 5,800 words: m1-m3 split in halves with the owner-clip interviews in between.
- `templates/`: a Swedish and an English minutes template (placeholders plus an HTML comment per section).
- `scripts/minutes.py`: one pass over the whole transcript. `scripts/minutes_chunked.py`: split into
  parts of about 1,500 words, take notes per part, then fill the template from the notes.
  `scripts/run_all.sh`: all models on all meetings. `scripts/rss_probe.py`: peak memory for one setting.

```sh
cd eval/minutes
python -m venv venv && venv/bin/pip install llama-cpp-python==0.3.38
mkdir -p models   # Q4_K_M files, pinned below
bash scripts/run_all.sh "$PWD/models" "$PWD/out" 2>&1 | grep '^{' | tee out-timings.jsonl
venv/bin/python scripts/minutes_chunked.py --model models/gemma-4-E4B-it-Q4_K_M.gguf \
  --transcript meetings/m4-long-mixed.md --template templates/protokoll-sv.md --lang sv \
  --out out/chunked_gemma-4-E4B-it_m4-long-mixed.md
```

| File | Repo @ revision | SHA-256 |
| --- | --- | --- |
| `gemma-4-E4B-it-Q4_K_M.gguf` | `unsloth/gemma-4-E4B-it-GGUF` @ `bfc15c382204943c3a8fff0c750b94ae2364d7a3` | `85a896a047553e842f25297ee5b031d64ff30147d9c4af17b1e4b394cd1fab87` |
| `Qwen3.5-4B-Q4_K_M.gguf` | `unsloth/Qwen3.5-4B-GGUF` @ `e87f176479d0855a907a41277aca2f8ee7a09523` | `00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4` |
| `Qwen3.5-9B-Q4_K_M.gguf` | `unsloth/Qwen3.5-9B-GGUF` @ `3885219b6810b007914f3a7950a8d1b469d598a5` | `03b74727a860a56338e042c4420bb3f04b2fec5734175f4cb9fa853daf52b7e8` |

Download URL: `https://huggingface.co/<repo>/resolve/<revision>/<file>`. `out/` and `models/` stay out of git.
