"""Tries the finishing on all 26 frames, in made-up clothes where the right answer is known, saved as a 1K JPG the way a model would. Counts every dot that's wrong.

    python -B try_colors.py              8 colors, with bare and with covered legs. The full-size pictures are skipped: the app's own tests check those
    python -B try_colors.py green red    only those

Run it after changing place.py, fullsize.py or finish.py. Every line should say that all frames are fine."""
import sys, json, io, subprocess, shutil; from pathlib import Path; from concurrent.futures import ThreadPoolExecutor
import os; os.chdir(Path(__file__).parent); sys.path[:0]=['.']; import recipe; OUTFITS=recipe.read()['finish']; sys.path.insert(1,OUTFITS); 
A_=sys.argv; sys.argv=['x']
import numpy as np; from PIL import Image; import bring as b, acts, colors, fullsize, lap; lap.know(b)
import tempfile; S=Path(tempfile.mkdtemp(prefix='studio-colors-'))
FR=sorted((recipe.STUDIO/'Results/Frames to paint').glob('*/*.png')); assert len(FR)==26,'Open the studio once, so her frames are made'
C={'red':(176,36,46),'brown':(120,72,60),'tan':(205,150,110),'white':(236,232,226),'black':(40,40,46),'blue':(60,90,190),'green':(40,120,70),'pink':(214,120,140)}
if len(A_)>1: C={k:C[k] for k in A_[1:]}
def dress(f,col,long):
    a=b.load(f); k=f.stem[:2]; c=b.rgb(a); m=fullsize.cloth(a)&~(b.yy<78 if k not in('10','11') else np.zeros((200,200),bool))
    sat=c.max(2)-c.min(2)
    if k in b.NAME:
        B=b.Body(k); m&=(c[...,0]<=c[...,1]+3)&(b.xx<150 if k not in('10','11') else True)
        if k=='01': m&=~((b.yy<100)&(b.xx<88))
        if k in('12','13','14','15'): m&=~(b.xx>148)
        if long:
            h=np.zeros((200,200),bool)
            for g in B.hands: h[tuple(np.array(g).T)]=True
            m|=(B.legs>=0)&b.on(a)&(b.box(h)==0)
    else:
        F=acts.Frame(k); m=F.clothes.copy()
    o=a.copy(); v=c.max(2); lum=np.clip(.72+(v-v[m].mean())/160,.35,1.15); dark=v<32; o[m,:3]=np.clip(np.array(col)[None]*lum[m][:,None],0,255); o[m&dark,:3]=(np.array(col)*.28).astype(int)
    return o,m,a
def go(x):
    name,long=x; d=S/f"{name}{' long' if long else ''}"; d.mkdir(); it=[]; T={}
    for f in FR:
        o,m,a=dress(f,C[name],long); T[f.stem]=(o,m,a); g=np.zeros((200,200,3),np.uint8); g[:]=(0,255,0); g[b.on(o)]=o[b.on(o)][:,:3]
        i=np.minimum((np.arange(1024)/5.12).astype(int),199); im=Image.fromarray(g[np.ix_(i,i)]); q=io.BytesIO(); im.save(q,'JPEG',quality=92); p=d/f'{f.stem} roll 1.png'; Image.open(q).save(p); it.append({'name':p.stem,'picture':str(p),'from':None})
    (d/'l.json').write_text(json.dumps(it)); r=subprocess.run([sys.executable,'-B','finish.py','poses',OUTFITS,str(d/'l.json'),str(d/'Out 1')],capture_output=True,text=True,env=os.environ|{'STUDIO_DOTS_ONLY':'1'})
    if r.returncode: return d.name,'FAILED '+r.stderr[-300:],[]
    L=[]
    for p in json.load(open(d/'Out 1/result.json',encoding='utf-8'))['poses']:
        if 'new' not in p: L.append((p['name'],'-',p['broke'])); continue
        z=b.load(d/'Out 1'/p['new']); o,m,a=T[p['name']]; n=str(p['notes']); way='same' if 'same frame again' in n else 'place' if 'exactly where' in n else 'acts' if p['name']>'17' else 'color'
        gone=int((b.on(o)&~b.on(z)).sum()); extra=int((~b.on(o)&b.on(z)).sum()); both=b.on(o)&b.on(z); df=np.abs(b.rgb(o)-b.rgb(z)).max(2)>40; L.append((p['name'],way,'gone',gone,'extra',extra,'clothes off',int((df&both&m).sum()),'hers off',int((df&both&~m).sum()),len(p['broke'])))
    return d.name,'',L
if __name__=='__main__':
    J=[(n,l) for n in C for l in (False,True)]
    with ThreadPoolExecutor(10) as t:
        wrong=0
        for n,e,L in t.map(go,J):
            bad=[x for x in L if x[1]=='-' or x[3]+x[5]+x[7]+x[9]>40]; w={}
            for x in L: w[x[1]]=w.get(x[1],0)+1
            wrong+=len(bad)+bool(e); print(f'## {n} {e} {w} fine {len(L)-len(bad)}/{len(L)}'); [print('   ',*x) for x in bad[:7]]
    if wrong: print('Kept to look at:',S)
    else: shutil.rmtree(S,ignore_errors=True)
    raise SystemExit(f'{wrong} are wrong' if wrong else 0)
