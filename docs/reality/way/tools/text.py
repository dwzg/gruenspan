# text.py nets.json out.txt map.json "keep parts or all" name=replacement... : the circuit as text, numbered anew, by a fixed shuffle
import json,sys,re,random
j=json.load(open(sys.argv[1])); keep=sys.argv[4]; keep=set(j['parts']) if keep=='all' else set(keep.split(','))
sub=dict(a.split('=',1) for a in sys.argv[5:])
def clean(s):
    for a,b in sub.items(): s=re.sub(a,b,s,flags=re.I)
    return s
rnd=random.Random('gruenspan-reality')
cls={}
for r in sorted(j['parts']):
    m=re.match(r'(R|C|L|D|Q|U|X|Y|F|T|Z)N?\d|(FB)|(IC\d)',r); k=(m.group(1) or m.group(2) or 'U') if m else 'J'
    v=j['parts'][r]['value'] or ''; k='U' if k.startswith('IC') else {'T':'Q','Z':'D','Y':'X'}.get(k,k)
    if re.match(r'(YELLOW|GREEN|RED|BLUE)\b',v): k='D'; j['parts'][r]['value']='LED '+v
    if re.match(r'PC\d',r): k='C'
    if re.match(r'JR\d',r): k='R'
    if re.match(r'(POWERSUPPLY)',v): k='J'
    cls.setdefault(k,[]).append(r)
new={}
for k,l in cls.items():
    rnd.shuffle(l)
    for i,r in enumerate(l):
        new[r]=f'{k}{i+1}'
        if not re.search(r'\d',r): j['parts'][r]['value']=((j['parts'][r]['value'] or '')+f' [{r}]').strip()
out=['# Parts','']
for r in sorted(keep,key=lambda r:(re.sub(r'\d','',new[r]),int(re.sub(r'\D','',new[r])))): out.append(f"{new[r]}: {clean(j['parts'][r]['value'] or '')}")
out+=['','# Nets','','Part.pin(name of the pin). What stands after "outside:" is not in this piece of the drawing.','']
n=0
for name,m in j['nets'].items():
    a=[x for x in m if x[0] in keep]; b=[x for x in m if x[0] not in keep]
    if not a: continue
    if re.match(r'N\d+$',name): n+=1; name=f'n{n}'
    f=lambda x:new[x[0]]+'.'+x[1]+(f'({x[2]})' if x[2] not in('','~',x[1]) else '')
    l=clean(name)+': '+' '.join(sorted(f(x) for x in a))
    if b: l+=' | outside: '+' '.join(sorted(f(x)+f"[{clean(j['parts'][x[0]]['value'] or '')}]" for x in b))
    out.append(l)
nt=[clean(t if isinstance(t,str) else t[3]) for t in j.get('notes',[])]
nt=[t for t in nt if t.strip() and '@@' not in t]
if nt: out+=['','# Words on the drawing','']+['- '+t for t in nt]
open(sys.argv[2],'w').write('\n'.join(out)+'\n'); json.dump(new,open(sys.argv[3],'w'),indent=1)
