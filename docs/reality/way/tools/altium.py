# altium.py in.SchDoc out.json : parts, nets and words of an Altium drawing (one sheet)
import sys,json,re,struct,olefile
raw=olefile.OleFileIO(sys.argv[1]).openstream('FileHeader').read(); recs=[]; o=0
while o+4<=len(raw):
    n,=struct.unpack('<I',raw[o:o+4]); kind=n>>24; n&=0xffffff; b=raw[o+4:o+4+n]; o+=4+n
    if kind: recs.append({'RECORD':'bin'}); continue
    d={}
    for f in b.rstrip(b'\0').split(b'|'):
        k,_,v=f.partition(b'='); k=k.decode('latin1').upper()
        if k.startswith('%UTF8%'): d[k[6:]]=v.decode('utf8','replace')
        elif k and k not in d: d[k]=v.decode('cp1252','replace')
    recs.append(d)
recs=recs[1:]                                   # the first is the header; OWNERINDEX counts from the next
I=lambda r,k:int(r.get(k,0) or 0)
def P(r,x='LOCATION.X',y='LOCATION.Y'): return (I(r,x)*100000+I(r,x+'_FRAC'),I(r,y)*100000+I(r,y+'_FRAC'))
comp={}; pins=[]; segs=[]; junc=set(); names=[]; notes=[]; binary=0
for i,r in enumerate(recs):
    t=r.get('RECORD')
    if t=='1': comp[i]={'part':I(r,'CURRENTPARTID') or 1,'mode':I(r,'DISPLAYMODE'),'lib':r.get('LIBREFERENCE',''),'desc':r.get('COMPONENTDESCRIPTION',''),'des':'?','par':{}}
for i,r in enumerate(recs):
    t=r.get('RECORD'); ow=I(r,'OWNERINDEX')
    if t=='bin': binary+=1
    elif t=='34' and ow in comp: comp[ow]['des']=r.get('TEXT','?')
    elif t=='41' and ow in comp: comp[ow]['par'][r.get('NAME','').lower()]=r.get('TEXT','')
    elif t=='2' and ow in comp:
        c=comp[ow]
        if I(r,'OWNERPARTID') not in(0,-1,c['part']) or I(r,'OWNERPARTDISPLAYMODE')!=c['mode']: continue
        x,y=P(r); l=I(r,'PINLENGTH')*100000+I(r,'PINLENGTH_FRAC'); d=I(r,'PINCONGLOMERATE')&3
        pins.append((ow,r.get('DESIGNATOR',''),r.get('NAME','').replace('\\',''),(x+(l,0,-l,0)[d],y+(0,l,0,-l)[d]),I(r,'OWNERPARTID')))
    elif t in('27','26'):
        pts=[P(r,f'X{k}',f'Y{k}') for k in range(1,I(r,'LOCATIONCOUNT')+1)]
        if t=='27': segs+=zip(pts,pts[1:])
    elif t=='29': junc.add(P(r))
    elif t in('25','17'): names.append((P(r),r.get('TEXT',''),'label' if t=='25' else 'power'))
    elif t=='18':
        x,y=P(r); w=I(r,'WIDTH')*100000; v=I(r,'STYLE')>=4
        names+= [((x,y),r.get('NAME',''),'port'),((x,y+w) if v else (x+w,y),r.get('NAME',''),'port')]
    elif t in('4','28'): notes.append([1,*P(r),' '.join(r.get('TEXT','').replace('~1',' ').split())])
par={}
def F(a):
    par.setdefault(a,a)
    while par[a]!=a: par[a]=par[par[a]]; a=par[a]
    return a
def U(a,b): par[F(a)]=F(b)
def on(p,s):
    (a,b),(c,d)=s; return min(a,c)-60000<=p[0]<=max(a,c)+60000 and min(b,d)-60000<=p[1]<=max(b,d)+60000 and abs((c-a)*(p[1]-b)-(d-b)*(p[0]-a))<=60000*max(abs(c-a),abs(d-b),1)
for i,s in enumerate(segs):
    F(('w',i))
    for j in range(i):
        q=segs[j]
        if any(on(p,q) for p in s) or any(on(p,s) for p in q): U(('w',i),('w',j))
for p in junc:
    h=[i for i,s in enumerate(segs) if on(p,s)]
    for a in h[1:]: U(('w',h[0]),('w',a))
near=lambda p:[i for i,s in enumerate(segs) if on(p,s)]
for k,p in enumerate(pins):
    F(('p',k))
    for i in near(p[3]): U(('p',k),('w',i))
    for m in range(k):
        if max(abs(pins[m][3][0]-p[3][0]),abs(pins[m][3][1]-p[3][1]))<60000: U(('p',k),('p',m))
loose=[]
for p,n,k in names:
    h=[('w',i) for i in near(p)]+[('p',i) for i,q in enumerate(pins) if max(abs(q[3][0]-p[0]),abs(q[3][1]-p[1]))<60000]
    if not h: loose.append((n,k,p)); continue
    for a in h: U(('n',n),a)
val=lambda c:next((c['par'][k] for k in('comment','value') if c['par'].get(k) and not c['par'][k].startswith('=')),None) or next((c['par'].get(c['par'][k][1:].lower()) for k in('comment','value') if c['par'].get(k,'').startswith('=')),None) or c['lib']
parts={}
for c in comp.values():
    e=parts.setdefault(c['des'],{'value':val(c),'type':c['desc'] or c['lib'],'par':c['par']})
grp={}; nm={}
for k in range(len(pins)): grp.setdefault(F(('p',k)),[]).append(k)
for p,n,k in names:
    if ('n',n) in par: nm.setdefault(F(('n',n)),{})[n]=k
nets={}; i=0
for g,l in grp.items():
    ns=sorted(nm.get(g,{}),key=lambda n:('power','port','label').index(nm[g][n]))
    if len(ns)>1: print('names on one net',ns)
    if not ns: i+=1
    m=nets.setdefault(ns[0] if ns else f'N{i}',[])
    for k in l:
        x=[comp[pins[k][0]]['des'],pins[k][1],pins[k][2]]
        if x not in m: m.append(x)
parts={r:p for r,p in parts.items() if any(x[0]==r for v in nets.values() for x in v)}
json.dump({'parts':parts,'nets':nets,'notes':notes,'ports':sorted({n for p,n,k in names if k=='port'})},open(sys.argv[2],'w'),indent=1)
print(len(comp),'symbols',len(parts),'parts',len(nets),'nets',len(pins),'pins',len(segs),'wire pieces; binary',binary,'; names that touch nothing',loose[:12]); print('one pin only',sum(len(v)==1 for v in nets.values()))
