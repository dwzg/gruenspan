# count.py run/p1 map.json : the judges side by side, by who said it
import re,sys,json,pathlib
r,m=pathlib.Path(sys.argv[1]),json.load(open(sys.argv[2])); J=[]
for j in sorted(r.glob('j[0-9]')):
    d={}
    for l in (j/'verdict.md').read_text().splitlines():
        c=[x.strip(' *`') for x in l.strip().strip('|').split('|')]
        if re.fullmatch(r'F\d+',c[0]): d[c[0]]=(c[1].lower(),c[2].lower(),c[3])
    J.append(d)
for f,w in sorted(m.items(),key=lambda x:x[1]):
    v=[d.get(f,('?','?','')) for d in J]
    s={x[0] for x in v}; b={x[1] for x in v}
    print(f'{w:10}{f:5}', '/'.join(sorted(s)),'|','/'.join(sorted(b)), '' if len(s)==len(b)==1 else '<-- DIFFER '+' || '.join(x[2][:260] for x in v))
