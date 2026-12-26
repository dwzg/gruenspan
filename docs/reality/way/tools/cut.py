# cut.py nets.json "sheet,sheet" "U1,U2" : the parts of whole sheets, and each supply chip named with what stands around it on its own sheet
import json,sys
j=json.load(open(sys.argv[1])); P=j['parts']; sh=set(filter(None,sys.argv[2].split(','))); keep={r for r,p in P.items() if str(p.get('sheet')).strip('/') in sh}
for u in filter(None,sys.argv[3].split(',')):
    keep.add(u); own={n for n,m in j['nets'].items() if any(x[0]==u for x in m)}
    of={}
    for n,m in j['nets'].items():
        for x in m: of.setdefault(x[0],set()).add(n)
    for n in own:
        if len(j['nets'][n])>14: continue
        keep|={x[0] for x in j['nets'][n] if P[x[0]].get('sheet')==P[u].get('sheet') and len(of[x[0]])<=8}
    keep|={r for r,s in of.items() if len(s)==2 and s<=own and P[r].get('sheet')==P[u].get('sheet')}
print(','.join(sorted(keep)))
