# compare.py a.json b.json : where two copies of one drawing differ
import json,sys
A,B=[json.load(open(f)) for f in sys.argv[1:3]]
for r in sorted(set(A['parts'])|set(B['parts'])):
    a,b=A['parts'].get(r),B['parts'].get(r)
    if not a or not b: print('part',r,'only in','a' if a else 'b',a or b)
    elif (a['value'] or '')!=(b['value'] or ''): print('value',r,repr(a['value']),repr(b['value']))
def pins(J): return {(x[0],str(x[1])):n for n,m in J['nets'].items() for x in m}
def sets(J): return {n:frozenset((x[0],str(x[1])) for x in m) for n,m in J['nets'].items() if m}
pa,pb=pins(A),pins(B); sa,sb=sets(A),sets(B)
print('pins',len(pa),len(pb),'only a',sorted(set(pa)-set(pb))[:40],'only b',sorted(set(pb)-set(pa))[:40])
vb=set(sb.values())
for n,m in sa.items():
    if m not in vb:
        near={pb.get(p) for p in m}; print('net a',n,sorted(m)[:12],'-> b',{k:sorted(sb[k]^m)[:12] for k in near if k})
print('same nets',sum(m in vb for m in sa.values()),'of',len(sa),len(sb)); 
print('names differ',[(n,pb[next(iter(m))]) for n,m in sa.items() if m in vb and pb[next(iter(m))]!=n and not(n[0]=='N' and n[1:].isdigit())][:20])
print('notes',set(map(str,A['notes']))^set(map(str,B['notes'])))
