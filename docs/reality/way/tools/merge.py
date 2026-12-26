# merge.py out.json main.json others.json... : sheets of one Altium project as one; nets of one name are one net, names without one stay apart
import json,sys,re,pathlib
out={'parts':{},'nets':{},'notes':[]}
for f in sys.argv[2:]:
    j=json.load(open(f)); s=pathlib.Path(f).stem
    for r,p in j['parts'].items():
        if r in out['parts']: continue      # units of one part on several sheets
        p['sheet']=s; out['parts'][r]=p
    for n,m in j['nets'].items():
        k=f'N{len(out["nets"])+1000}' if re.fullmatch(r'N\d+',n) else n
        l=out['nets'].setdefault(k,[]); l+=[x for x in m if x not in l]
    if f==sys.argv[2]: out['notes']=j['notes']
json.dump(out,open(sys.argv[1],'w'),indent=1); print(len(out['parts']),len(out['nets']))
