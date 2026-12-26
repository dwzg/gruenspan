# kinet.py net.xml out.json [fields] : parts with their sheet, nets, from KiCad's netlist
import sys,json,re,xml.etree.ElementTree as E
t=E.parse(sys.argv[1]).getroot(); parts={}; 
for c in t.iter('comp'):
    l=c.find('libsource'); f={x.get('name'):x.text or '' for x in c.iter('field')}
    parts[c.get('ref')]={'value':c.findtext('value') or '','type':l.get('part'),'desc':l.get('description') or '','sheet':c.find('sheetpath').get('names'),'dnp':any(p.get('name')=='dnp' for p in c.iter('property')),'fields':f}
nets={}
for n in t.iter('net'):
    k=n.get('name'); m=[[x.get('ref'),x.get('pin'),re.sub(r'_\d+$','',x.get('pinfunction') or '')] for x in n.iter('node')]
    if k.startswith(('Net-(','unconnected-(')): k='N'+n.get('code')
    nets[k]=m
json.dump({'parts':parts,'nets':nets,'notes':[]},open(sys.argv[2],'w'),indent=1); print(len(parts),len(nets))
