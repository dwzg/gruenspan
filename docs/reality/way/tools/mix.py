# mix.py run/p1 out-dir map.json : findings of all, and the lines of before.md, in one form, order by hash
import re,sys,json,hashlib,pathlib
src,out,mp=map(pathlib.Path,sys.argv[1:4]); out.mkdir(parents=True,exist_ok=True); items=[]
K=['parts','what','when','why']
for h in sorted(src.iterdir()):
    f=h/'findings.md'
    if not re.fullmatch(r'r\d|d',h.name) or not f.exists(): continue
    bl=re.split(r'(?m)^#+ *(\d+)\b.*$',f.read_text())
    for n,t in zip(bl[1::2],bl[2::2]):
        p=re.split(r'(?mi)^[-* ]*(parts|what|when|why)(?:\**\s*:\**|\*+)\s*',t); d={a.lower():' '.join(b.split()) for a,b in zip(p[1::2],p[2::2])}
        if set(d)!=set(K) or not all(d.values()): sys.exit(f'FORM {h.name} {n} {list(d)}')
        items.append((h.name+'#'+n,'\n'.join(f'{k}: {d.get(k,"")}' for k in K)))
b=src/'d'/'before.md'
if b.exists():
    for m in re.finditer(r'(?ms)^(?:#+ *)?(\d+)[.)]?\s+(.*?)(?=^(?:#+ *)?\d+[.)]?\s|\n\n(?=\S)|\Z)',b.read_text()):
        items.append(('before#'+m[1],' '.join(m[2].replace('**','').split())))
items.sort(key=lambda i:hashlib.sha256((src.name+i[0]+i[1]).encode()).hexdigest())
m={}; o=[]
for i,(w,t) in enumerate(items,1): m[f'F{i}']=w; o.append(f'## F{i}\n\n{t}\n')
(out/'findings.md').write_text('\n'.join(o)); mp.write_text(json.dumps(m,indent=1))
for w in ('gruenspan','ngspice','before.md','proof','cargo','describ','reader','netlist against'):
    for i,(a,t) in enumerate(items,1):
        if w in t.lower(): print('TELLS',w,f'F{i}',a)
print(len(items),m)
