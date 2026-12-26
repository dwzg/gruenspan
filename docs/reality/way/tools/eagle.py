# eagle.py in.sch out.json : parts, nets with pads and pin names, and the words of an Eagle drawing (XML)
import sys,json,re,xml.etree.ElementTree as E
t=E.fromstring(open(sys.argv[1],'rb').read()); dev={}; gates={}
for lib in t.iter('library'):
    for ds in lib.iter('deviceset'):
        for d in ds.iter('device'):
            k=(lib.get('name'),ds.get('name'),d.get('name') or '')
            dev[k]={}
            for c in d.iter('connect'): dev[k][(c.get('gate'),c.get('pin'))]=c.get('pad').split()
parts={}; pk={}
for p in t.iter('part'):
    k=(p.get('library'),p.get('deviceset'),p.get('device') or ''); pk[p.get('name')]=k
    if not dev.get(k): continue          # frames, supplies, logos: nothing that is soldered
    v=p.get('value'); d=(p.get('deviceset')+(p.get('device') or '')).replace('*',p.get('technology') or '')
    parts[p.get('name')]={'value':v if v and v!=p.get('deviceset') else d,'type':d}
nets={}; seen=set(); sheet={}
for i,s in enumerate(t.iter('sheet'),1):
    for q in s.iter('instance'): sheet.setdefault(q.get('part'),i)
    for n in s.iter('net'):
        m=nets.setdefault(n.get('name'),[])
        for r in n.iter('pinref'):
            if r.get('part') not in parts: continue
            for pad in dev[pk[r.get('part')]].get((r.get('gate'),r.get('pin')),['?']):
                x=[r.get('part'),pad,r.get('pin').split('@')[0]]
                if x not in m: m.append(x)
                seen.add((r.get('part'),pad))
# pins that go nowhere, of parts with more than two pins
i=0
for r in parts:
    c=dev[pk[r]]
    if sum(map(len,c.values()))<3: continue
    for (g,pin),pads in c.items():
        if not any((r,p) in seen for p in pads): i+=1; nets[f'N{90000+i}']=[[r,p,pin.split('@')[0]] for p in pads]
for r,p in parts.items(): p['sheet']=sheet.get(r)
notes=[[j,x.get('x'),x.get('y'),' '.join((x.text or '').split())] for j,s in enumerate(t.iter('sheet'),1) for x in s.findall('./plain/text')]
nets={(k if '$' not in k else 'N'+re.sub(r'\D','',k)):v for k,v in nets.items() if v}
json.dump({'parts':parts,'nets':nets,'notes':notes},open(sys.argv[2],'w'),indent=1)
print(len(parts),'parts',len(nets),'nets',max(sheet.values()),'sheets',sum(len(v)for v in nets.values()),'pins; ? pads',sum(x[1]=='?' for v in nets.values() for x in v))
