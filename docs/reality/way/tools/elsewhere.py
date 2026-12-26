# elsewhere.py folder transcript : tool calls of a hand that name the web or a folder not its own; counts its steps
import json,sys,re
own,f=sys.argv[1:3]; n=0; tools={}
for l in open(f):
    try: j=json.loads(l)
    except Exception: continue
    c=(j.get('message') or {}).get('content')
    if not isinstance(c,list): continue
    for x in c:
        if x.get('type')!='tool_use': continue
        n+=1; tools[x['name']]=tools.get(x['name'],0)+1; s=json.dumps(x['input'],ensure_ascii=False)
        bad=[]
        if re.search(r'Web|Fetch|mcp__|Agent',x['name']): bad.append('TOOL '+x['name'])
        if re.search(r'https?://|\bcurl\b|\bwget\b|\bgit (clone|log|show|fetch)|\bpip install|\bcargo (add|install|search)',s): bad.append('WEB')
        for p in set(re.findall(r'(?<![\w.$}/])/(?:home|root|tmp|usr|opt|etc)[\w./*-]*',s)):
            if not p.startswith(own): bad.append(p)
        if '..' in s and re.search(r'\.\./\.\./',s): bad.append('../..')
        if bad: print(n,x['name'],bad,'|',s[:160].replace('\\n',' ; '))
print('steps',n,tools)
