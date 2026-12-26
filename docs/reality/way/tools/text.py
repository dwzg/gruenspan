# text.py nets.json out.md map.json "keep parts or all" [names file] : the circuit as text, numbered anew by a fixed shuffle
# names file: lines "regex<TAB>replacement"; replacement @@ drops a note. What is outside of the cut is listed by pin, or counted by kind where it is much.
import json,sys,re,random,collections
j=json.load(open(sys.argv[1])); P=j['parts']; keep=set(P) if sys.argv[4]=='all' else set(sys.argv[4].split(','))
assert keep<=set(P), keep-set(P)
sub=[l.rstrip('\n').split('\t') for l in open(sys.argv[5])] if len(sys.argv)>5 else []
def clean(s,note=False):
    for a,b in sub:
        if b=='@@' and not note: continue
        s=re.sub(a,b,s,flags=re.I)
    return ' '.join(s.split())
rnd=random.Random('gruenspan-reality'); cls={}; fix={'IC':'U','T':'Q','Z':'D','LED':'D','Y':'X','S':'SW','BUT':'SW','JP':'J','CON':'J','CN':'J','P':'J','SV':'J','XF':'T','B':'BT','PTC':'F'}
known={'R','C','L','D','Q','U','X','F','FB','RN','SW','J','TP','K','BT','NT','MH','T','VR','OK','RV','SJ'}
def val(r):
    p=P[r]; v=(p.get('value') or '').strip(); t=(p.get('type') or '').strip(); k=re.match(r'[A-Z]*',r).group()
    if k not in('R','C','L','RN','CP') and t and t.lower() not in v.lower() and v.lower() not in t.lower(): v+=f' ({t})'
    elif k not in('R','C','L','RN','CP') and len(t)>len(v): v=t
    if p.get('dnp') and 'DNP' not in v: v+=' DNP'
    return v
for r in sorted(P):
    m=re.match(r'([A-Z]+)[$]?[?]?\d*[A-Z]?$',r); k=m.group(1) if m else 'J'; k=fix.get(k,k)
    v=val(r)
    if re.match(r'(LED\W|YELLOW|GREEN|RED|BLUE)\b',v,re.I): k='D'
    if 'CRYSTAL' in v.upper(): k='X'
    if k not in known: k='J'
    cls.setdefault(k,[]).append(r)
new={}
for k,l in cls.items():
    rnd.shuffle(l); i=0
    for r in [x for x in l if x in keep]+[x for x in l if x not in keep]: i+=1; new[r]=f'{k}{i}'
V={r:clean(val(r)+('' if re.search(r'\d',r) or 'conn' in val(r).lower() and 0 else f' [{r}]')) for r in P}
O={r:v if len(v)<70 else v[:66]+'…' for r,v in V.items()}   # shorter outside
num=lambda s:(re.sub(r'\d','',s),int(re.sub(r'\D','',s) or 0))
out=['# Parts','']+[f'{new[r]}: {V[r]}' for r in sorted(keep,key=lambda r:num(new[r]))]
out+=['','# Nets','','Part.pin(name of the pin).']
if len(keep)<len(P) or j.get('gone'): out+=['This is a piece of a larger drawing. What stands after "outside:" is on the same net, but not in this piece.']
out+=['']; n=0; netof=collections.defaultdict(set)
for name,m in j['nets'].items():
    for x in m: netof[x[0]].add(name)
short=lambda s: clean(re.sub(r'^/([^/]+/)*','',s))
for name,m in j['nets'].items():
    a=[x for x in m if x[0] in keep]; b=[x for x in m if x[0] not in keep]
    if not a: continue
    if re.match(r'N\d+$',name): n+=1; nn=f'n{n}'
    else: nn=short(name)
    f=lambda x:new[x[0]]+'.'+x[1]+(f'({clean(x[2])})' if x[2] not in('','~',x[1]) else '')
    l=nn+': '+' '.join(sorted(map(f,a),key=lambda s:(num(s.split('.')[0]),s)))
    if b and len(b)<=12: l+=' | outside: '+', '.join(sorted(f(x)+f' of [{O[x[0]]}]' for x in b))
    elif b:
        c=collections.Counter()
        for x in b:
            o=[short(q) for q in netof[x[0]] if q!=name]
            if len(netof[x[0]])==2 and sum(1 for _ in o)==1 and re.match(r'(C|R|L|FB)',new[x[0]]): c[f"{O[x[0]]} to {'another net' if re.fullmatch(r'N[0-9]+',o[0]) else o[0]}"]+=1
            else: c[f'{new[x[0]]} [{O[x[0]]}]']+=1
        l+=f' | outside: {len(b)} pins: '+', '.join(f'{k}'+(f' ({v}x)' if v>1 else '') for k,v in c.most_common(40))+(' and more' if len(c)>40 else '')
    for g in j.get('gone',{}).get(name,[]): l+=(', ' if ' | outside: ' in l else ' | outside: ')+g
    out.append(l)
N=lambda s:re.sub(r'(?<![\w$])[A-Z]{1,3}\d+(?!\w)',lambda m:new.get(m.group(),m.group()),s)   # part names in the words too
nt=[clean(N(t if isinstance(t,str) else t[3]),True) for t in j.get('notes',[])]
nt=[t for t in dict.fromkeys(nt) if re.search(r'[A-Za-z]{2}',t) and '@@' not in t and not t.startswith('=')]
if nt: out+=['','# Words on the drawing','']+['- '+t for t in nt]
open(sys.argv[2],'w').write('\n'.join(out)+'\n'); json.dump({r:new[r] for r in keep},open(sys.argv[3],'w'),indent=1); print(len(keep),'parts',sum(map(len,out)),'letters')
