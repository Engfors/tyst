import sys, resource, time
from llama_cpp import Llama
ctx = int(sys.argv[2]); fa = sys.argv[3] == "fa"
llm = Llama(model_path=sys.argv[1], n_ctx=ctx, n_threads=4, flash_attn=fa, verbose=False)
text = open(sys.argv[4]).read()
toks = llm.tokenize(text.encode())[: ctx - 64]
llm.eval(toks)
print(ctx, "fa" if fa else "nofa", len(toks), "tokens, peak RSS MB", round(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024))
