# pic.py out-dir name image nx ny [crop x0 y0 x1 y1 as parts of one] : overview and overlapping tiles
import sys,os
from PIL import Image
Image.MAX_IMAGE_PIXELS=None
o,n,f,nx,ny=sys.argv[1],sys.argv[2],sys.argv[3],int(sys.argv[4]),int(sys.argv[5]); im=Image.open(f).convert('RGB'); W,H=im.size
if len(sys.argv)>6: a=[float(v) for v in sys.argv[6:10]]; im=im.crop((int(a[0]*W),int(a[1]*H),int(a[2]*W),int(a[3]*H))); W,H=im.size
if W<2000: im=im.resize((W*3,H*3),Image.LANCZOS); W,H=im.size
os.makedirs(o,exist_ok=True); w=im.copy(); w.thumbnail((1700,1700)); w.save(f'{o}/{n}whole.png')
tw=int(W/nx*(1.2 if nx>1 else 1)); th=int(H/ny*(1.2 if ny>1 else 1))
for j in range(ny):
    for i in range(nx):
        x=int(i*(W-tw)/max(nx-1,1)); y=int(j*(H-th)/max(ny-1,1)); t=im.crop((x,y,x+tw,y+th)); t.thumbnail((1700,1700)); t.save(f'{o}/{n}row{j+1}-col{i+1}.png')
print(n,W,H,'tile',tw,th)
