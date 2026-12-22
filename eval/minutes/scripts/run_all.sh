#!/bin/bash
# usage: run_all.sh <models dir> <out dir> [threads]
M=$1; O=$2; T=${3:-}
mkdir -p "$O"
D=$(cd "$(dirname "$0")/.." && pwd)
for model in Qwen3.5-4B gemma-4-E4B-it Qwen3.5-9B; do
  for job in "m1-sv-sync sv protokoll-sv" "m2-mixed-customer sv protokoll-sv" "m3-en-planning en minutes-en" "m4-long-mixed sv protokoll-sv"; do
    set -- $job
    out="$O/${model}_$1.md"
    [ -s "$out" ] && continue
    "$D/venv/bin/python" -I "$D/scripts/minutes.py" --model "$M/$model-Q4_K_M.gguf" --transcript "$D/meetings/$1.md" \
      --template "$D/templates/$3.md" --lang "$2" --out "$out" ${T:+--threads $T} || echo "FAILED $model $1"
  done
done
echo ALL_DONE
