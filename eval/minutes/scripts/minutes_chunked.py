"""Chunked variant: extract notes per part of the transcript, then fill the template from the notes."""
import argparse, json, re, time
from pathlib import Path
from llama_cpp import Llama
import minutes as base

EXTRACT = {
 "sv": ("Du läser en del av en automatisk transkribering av ett möte. Talarna heter \"Me\" och \"Others\" (flera personer). "
        "Lista alla beslut och alla åtgärder om arbetet i den här delen, en punkt var.\n"
        "Regler:\n"
        "- Åtgärd = något någon ska göra efter mötet. Det som redan är gjort är ingen åtgärd; hoppa över det.\n"
        "- Hoppa över småprat och privata saker: lunch, fika, ledighet, hem, hobbyer, språkkurser.\n"
        "- Skriv vem (namn bara om det tydligt sägs vem, annars Me eller Others), vad, och när. Skriv \"okänt\" om ingen tid sades; gissa aldrig en tid.\n"
        "- Förslag som avslogs eller sköts upp är inga beslut.\n"
        "- Lista också datum som ändrades (från vad till vad).\n"
        "Använd bara det som sägs, hitta aldrig på. Skriv \"Inget\" om delen saknar sådant. Skriv på svenska."),
 "en": ("You read part of an automatic meeting transcript. The speakers are \"Me\" and \"Others\" (several people). "
        "List all decisions and all action items about the work in this part, one bullet each.\n"
        "Rules:\n"
        "- An action is something someone will do after the meeting. Things already done are not actions; skip them.\n"
        "- Skip small talk and private matters: lunch, coffee, time off, home, hobbies, language classes.\n"
        "- Write who (a name only if it is clearly said who, otherwise Me or Others), what, and when. Write \"unknown\" if no time was said; never guess a time.\n"
        "- Proposals that were rejected or postponed are not decisions.\n"
        "- Also list dates that changed (from what to what).\n"
        "Use only what is said, never invent. Write \"None\" if the part has none. Write in English."),
}
MERGE_NOTE = {
 "sv": ("Om ett senare beslut ändrar ett tidigare gäller det senare. Slå ihop dubbletter så att varje beslut och varje åtgärd "
        "bara står en gång. Behåll namn och tider exakt som i anteckningarna."),
 "en": ("A later decision overrides an earlier one. Merge duplicates so each decision and each action appears once. "
        "Keep names and times exactly as in the notes."),
}

def chat(llm, system, user, max_tokens):
    prompt = base.render_prompt(llm, [{"role": "system", "content": system}, {"role": "user", "content": user}])
    n = len(llm.tokenize(prompt.encode(), add_bos=False, special=True))
    r = llm.create_completion(prompt, max_tokens=max_tokens, temperature=0.2, top_p=0.9, repeat_penalty=1.05)
    return re.sub(r"<think>.*?</think>\s*", "", r["choices"][0]["text"], flags=re.S).strip(), n

def main():
    ap = argparse.ArgumentParser()
    for k in ("model", "transcript", "template", "out"): ap.add_argument("--" + k, required=True)
    ap.add_argument("--lang", choices=["sv", "en"], required=True)
    ap.add_argument("--chunk-words", type=int, default=1500); ap.add_argument("--threads", type=int)
    a = ap.parse_args()
    text = Path(a.transcript).read_text(); meta = base.front(text)
    body = text.split("---", 2)[2]
    paras = [p for p in body.split("\n\n") if p.strip()]
    chunks, cur = [], []
    for p in paras:
        cur.append(p)
        if sum(len(x.split()) for x in cur) >= a.chunk_words: chunks.append("\n\n".join(cur)); cur = []
    if cur: chunks.append("\n\n".join(cur))
    t0 = time.time()
    llm = Llama(model_path=a.model, n_ctx=8192, n_threads=a.threads, verbose=False)
    notes, ptok = [], 0
    for i, c in enumerate(chunks):
        out, n = chat(llm, EXTRACT[a.lang], c, 600); ptok += n
        notes.append(f"### Del {i+1}\n{out}")
    template = Path(a.template).read_text().replace("{{title}}", meta.get("title", "")).replace("{{date}}", meta.get("date", ""))
    merge_user = (f"Mall / Template:\n\n{template}\n\nAnteckningar från mötet, i ordning / Notes from the meeting, in order:\n\n"
                  + "\n\n".join(notes) + "\n\n" + MERGE_NOTE[a.lang])
    final, n = chat(llm, base.SYSTEM[a.lang], merge_user, 1500); ptok += n
    Path(a.out).write_text(final + "\n")
    Path(a.out).with_suffix(".notes.md").write_text("\n\n".join(notes) + "\n")
    stats = {"model": Path(a.model).name, "transcript": Path(a.transcript).name, "mode": "chunked", "chunks": len(chunks),
             "prompt_tokens_total": ptok, "total_s": round(time.time() - t0, 1)}
    Path(a.out).with_suffix(".json").write_text(json.dumps(stats, indent=1)); print(json.dumps(stats))

if __name__ == "__main__":
    main()
