"""Generate meeting minutes from a Tyst transcript with a local GGUF model (eval spike)."""
import argparse, json, re, sys, time, datetime
from pathlib import Path
import jinja2
from llama_cpp import Llama

SYSTEM = {
 "sv": ("Du skriver mötesprotokoll utifrån en automatisk transkribering. Talarna heter \"Me\" (användaren som spelade in) "
        "och \"Others\" (alla andra deltagare, flera personer). Använd personernas namn när de nämns i samtalet. "
        "Använd bara det som sägs i transkriberingen, hitta aldrig på något. Mötet kan växla mellan svenska och engelska; "
        "skriv protokollet på svenska. Fyll i mallen: behåll rubrikerna exakt, ersätt varje HTML-kommentar med punkter enligt "
        "instruktionen i den. Svara bara med det ifyllda protokollet."),
 "en": ("You write meeting minutes from an automatic transcript. The speakers are \"Me\" (the user who recorded) and "
        "\"Others\" (all other participants, several people). Use people's names when they are mentioned. "
        "Use only what is said in the transcript, never invent anything. The meeting may switch between Swedish and English; "
        "write the minutes in English. Fill in the template: keep the headings exactly, replace each HTML comment with bullets "
        "following its instruction. Reply with the filled-in minutes only."),
}

def front(text):
    m = re.match(r"---\n(.*?)\n---\n", text, re.S)
    meta = dict(re.findall(r"^(\w+): \"?(.*?)\"?$", m.group(1), re.M)) if m else {}
    return meta

def render_prompt(llm, messages):
    tpl = llm.metadata.get("tokenizer.chat_template")
    env = jinja2.Environment(loader=jinja2.BaseLoader(), trim_blocks=True, lstrip_blocks=True)
    def raise_exception(msg): raise ValueError(msg)
    env.globals["raise_exception"] = raise_exception
    env.globals["strftime_now"] = lambda f: datetime.datetime.now().strftime(f)
    return env.from_string(tpl).render(messages=messages, add_generation_prompt=True, enable_thinking=False,
                                       bos_token="", eos_token="")

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--model", required=True); ap.add_argument("--transcript", required=True)
    ap.add_argument("--template", required=True); ap.add_argument("--lang", choices=["sv", "en"], required=True)
    ap.add_argument("--out", required=True); ap.add_argument("--ctx", type=int, default=16384)
    ap.add_argument("--threads", type=int, default=None)
    a = ap.parse_args()
    transcript = Path(a.transcript).read_text()
    meta = front(transcript)
    template = Path(a.template).read_text().replace("{{title}}", meta.get("title", "")).replace("{{date}}", meta.get("date", ""))
    user = f"Mall / Template:\n\n{template}\n\nTranskribering / Transcript:\n\n{transcript}"
    t0 = time.time()
    llm = Llama(model_path=a.model, n_ctx=a.ctx, n_threads=a.threads, verbose=False)
    load_s = time.time() - t0
    prompt = render_prompt(llm, [{"role": "system", "content": SYSTEM[a.lang]}, {"role": "user", "content": user}])
    n_prompt = len(llm.tokenize(prompt.encode(), add_bos=False, special=True))
    first = None; out = []; t1 = time.time()
    for chunk in llm.create_completion(prompt, max_tokens=1500, temperature=0.2, top_p=0.9, repeat_penalty=1.05, stream=True):
        if first is None: first = time.time()
        out.append(chunk["choices"][0]["text"])
    t2 = time.time()
    text = "".join(out).strip()
    text = re.sub(r"<think>.*?</think>\s*", "", text, flags=re.S)
    n_gen = len(llm.tokenize(text.encode(), add_bos=False))
    Path(a.out).write_text(text + "\n")
    stats = {"model": Path(a.model).name, "transcript": Path(a.transcript).name, "lang": a.lang,
             "prompt_tokens": n_prompt, "gen_tokens": n_gen, "load_s": round(load_s, 1),
             "prefill_s": round(first - t1, 1), "gen_s": round(t2 - first, 1), "total_s": round(t2 - t0, 1),
             "prefill_tok_s": round(n_prompt / max(first - t1, 1e-6), 1), "gen_tok_s": round(n_gen / max(t2 - first, 1e-6), 1)}
    Path(a.out).with_suffix(".json").write_text(json.dumps(stats, indent=1))
    print(json.dumps(stats))

if __name__ == "__main__":
    main()
