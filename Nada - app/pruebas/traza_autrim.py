"""Lee de la imagen la curva de altura que AUTRIM dibuja en cada vídeo local. No modifica ni descarga vídeos.
Descarta los cuadros que no son la pantalla de la curva (rótulos, avisos) y guarda aparte las rayas verticales (sam, khali y vibhag según su color).
Resultado: Laboratorio/Nada-ragas/traza-autrim/NNN.npz con la altura en cents sobre el Sa de su eje cada 10 ms.
Es la referencia de AUTRIM (PRAAT revisado por ellos), no la verdad acústica. Resolución: 5 a 6 cents por píxel.
Uso: python traza_autrim.py [NNN ...]"""
import json, re, subprocess, sys
sys.stdout.reconfigure(encoding='utf-8')
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import numpy as np
RAIZ=Path(__file__).resolve().parents[2]; P=RAIZ/'Laboratorio/Nada-ragas'; SAL=P/'traza-autrim'
V=[v['archivo'] for v in json.loads((P/'catalogo.json').read_text(encoding='utf-8-sig'))['videos']]
PXS=70.7            # píxeles por segundo; se vuelve a medir en cada vídeo
CUR,X0,X1,Y0,Y1=640,656,1272,206,648   # solo la mitad derecha: la izquierda se desvanece
PASO=7.0            # segundos entre cuadros leídos (caben 8,7 a la derecha del cursor)

def imagen(i,t):
    b=subprocess.check_output(['ffmpeg','-v','error','-ss',str(t),'-i',str(RAIZ/'Videos de ragas'/V[i]),'-frames:v','1','-pix_fmt','rgb24','-f','rawvideo','-'])
    return np.frombuffer(b,np.uint8).reshape(720,1280,3).astype(float)
def eje(i):
    """Filas de las líneas: Sa agudo y Sa (rojas, primera y última), y la nota de cada línea gris."""
    im=[imagen(i,t)[:,60:] for t in (45,70,95)]; r=np.median(np.stack([np.median(q,1) for q in im]),0)
    # los números del eje de tiempo: primera fila, por debajo de la 600, con tinta repartida en los tres cuadros
    def tinta(q,y): x=np.flatnonzero(q[y].mean(1)<110); return len(x)>12 and np.ptp(x)>800
    pie=next((y for y in range(600,Y1) if all(tinta(q,y) for q in im)),Y1)
    s=np.clip(r[:,0]-r[:,1]-15,0,None); s[:Y0]=0; s[Y1:]=0
    g=[]; y=0
    while y<720:
        if s[y]>0:
            a=y
            while s[y]>0: y+=1
            g.append(float((np.arange(a,y)*s[a:y]).sum()/s[a:y].sum()))
        y+=1
    lum=r.mean(1); notas=set()
    for y in range(Y0,Y1):
        if lum[y]<np.median(lum[max(Y0,y-6):y+7])-5:
            c=1200*(g[-1]-y)/(g[-1]-g[0]); 
            if abs((c+50)%100-50)<14: notas.add(int(round(c/100))%12)
    return g,sorted(notas),pie
def lee(i):
    f=str(RAIZ/'Videos de ragas'/V[i]); g,notas,pie=eje(i); oct_=g[-1]-g[0]
    p=subprocess.Popen(['ffmpeg','-hide_banner','-threads','2','-i',f,'-an','-vf',
        f"select='isnan(prev_selected_t)+gte(t-prev_selected_t,{PASO})',showinfo,crop={X1-X0}:{Y1-Y0}:{X0}:{Y0},format=rgb24",'-fps_mode','passthrough','-f','rawvideo','-'],stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    b,e=p.communicate(); n=(X1-X0)*(Y1-Y0); ts=[float(x) for x in re.findall(r'pts_time:\s*([\d.]+)',e.decode('utf8','replace'))]
    Q=np.frombuffer(b,np.uint8).reshape(-1,Y1-Y0,X1-X0,3); assert len(Q)==len(ts)>5,(V[i],len(Q),len(ts))
    yy=np.arange(Y0,Y1)[:,None]; C=[]; A=[]
    VAL=[]; VER=[]; fs=[int(round(y))-Y0 for y in (g[0],g[-1])]
    for k,im in enumerate(Q):
        im=im.astype(float); q=im.mean(2); q[pie-1-Y0:]=np.median(q); fondo=np.median(q); red=im[:,:,0]-im[:,:,1]
        # la pantalla de la curva: fondo gris claro y las dos líneas rojas de Sa en su sitio; la compresión borra a ratos una de las dos
        rj=[max(np.mean(red[f+u]>25) for u in (-1,0,1)) for f in fs]; bien=130<fondo<215 and max(rj)>.6 and min(rj)>.1; VAL.append(bien)
        o=np.clip(95-q,0,None); o[q>75]=0                      # los puntos son negros; las líneas, grises o rojas
        for x in np.flatnonzero((q>fondo+38).sum(0)>=2): o[:,max(0,x-4):x+5]=0   # rótulos con la letra de la canción
        if bien:   # rayas verticales: roja entera (sam), roja de puntos (se toma por khali), gris (otra división)
            cr=np.mean(red,0); cr-=np.median(cr); cl=np.median(q,0); cl=np.median(cl)-cl; S=np.convolve(cr,np.ones(5),'same'); L=np.convolve(cl,np.ones(5),'same')
            for x in range(4,X1-X0-4):
                if S[x]>40 and S[x]==S[x-4:x+5].max(): VER.append((k,float((np.arange(x-2,x+3)*cr[x-2:x+3]).sum()/S[x]),1 if S[x]>140 else 2))
                elif L[x]>25 and L[x]==L[x-4:x+5].max() and S[x-4:x+5].max()<40: VER.append((k,float((np.arange(x-2,x+3)*cl[x-2:x+3]).sum()/L[x]),3))
        w=o.sum(0)*bien; ok=w>40
        c=np.where(ok,1200*(g[-1]-(o*yy).sum(0)/np.maximum(w,1e-9))/oct_,np.nan); m=o>0
        alto=np.where(ok,(Y1-Y0-m[::-1].argmax(0))-m.argmax(0),0); C.append(c); A.append(alto*1200/oct_)
    C=np.array(C);A=np.array(A)
    # velocidad: el solape entre cuadros seguidos debe repetir la misma curva
    v=[]
    for k in range(5,len(ts)-1,max(1,len(ts)//25)):
        d=ts[k+1]-ts[k]; best=[]
        for s in range(int(66*d),int(76*d)):
            if s>=X1-X0-40: break
            a,b2=C[k][s:],C[k+1][:X1-X0-s]; z=~np.isnan(a)&~np.isnan(b2)
            if z.sum()>25: best.append((np.median(np.abs(a[z]-b2[z])),s/d))
        if best and min(best)[0]<8: v.append(min(best)[1])
    pxs=float(np.median(v)) if len(v)>3 else PXS
    dur=ts[-1]+10; N=int(dur*100); cu=np.full(N,np.nan); al=np.zeros(N); rep=[]
    x=np.arange(X0,X1)-CUR; t10=np.arange(N)/100
    for k,t in enumerate(ts):
        tt=t+x/pxs; a=int(np.ceil(tt[0]*100)); b3=min(N,int(tt[-1]*100)); j=(t10[a:b3]-tt[0])*pxs; j0=j.astype(int); fr=j-j0
        c=C[k][j0]*(1-fr)+C[k][j0+1]*fr; h=np.maximum(A[k][j0],A[k][j0+1]); h=np.maximum(h,np.abs(C[k][j0]-C[k][j0+1]))
        z=~np.isnan(cu[a:b3])&~np.isnan(c); rep.append(np.abs(cu[a:b3][z]-c[z])); u=np.isnan(cu[a:b3]); cu[a:b3][u]=c[u]; al[a:b3][u]=h[u]
    val=np.zeros(N,bool)
    for k,t in enumerate(ts):
        if VAL[k]: val[int((t+x[0]/pxs)*100):int((t+x[-1]/pxs)*100)]=True
    # rayas verticales: cada una se ve en uno o dos cuadros; se agrupan a menos de 60 ms
    def rayas(tipo):
        h=sorted(ts[k]+(X0+xx-CUR)/pxs for k,xx,q2 in VER if q2==tipo); o=[]
        for y in h:
            if o and y-o[-1][-1]<.06: o[-1].append(y)
            else: o.append([y])
        return [float(np.mean(u)) for u in o]
    rep=np.concatenate(rep); SAL.mkdir(exist_ok=True)
    np.savez_compressed(SAL/f'{i+1:03d}.npz',c=cu.astype(np.float32),alto=al.astype(np.float32),pxs=pxs,octava_px=oct_,notas=notas,rojas=g,valido=val,sam=rayas(1),khali=rayas(2),vibhag=rayas(3))
    return f'{i+1:03d} {V[i].split("/")[1][:34]:34s} pxs {pxs:.2f} ({len(v)}) oct {oct_:.1f} notas {notas} pie {pie} vale {100*val.mean():.0f}% sam {len(rayas(1))} khali {len(rayas(2))} vibhag {len(rayas(3))} cubre {100*np.mean(~np.isnan(cu)):.0f}% repite {np.median(rep) if len(rep) else -1:.1f} c'
if __name__=='__main__':
    ids=[int(a)-1 for a in sys.argv[1:]] or [i for i in range(len(V)) if not (SAL/f'{i+1:03d}.npz').exists()]
    with ThreadPoolExecutor(4) as t:
        for r in t.map(lee,ids): print(r,flush=True)
