#!/usr/bin/env python3
"""Decodifica una melodia de raga: tonica, svaras, afinacion, ascenso, andolan y frases repetidas.
Uso: python analiza_raga.py audio.mp3 [--tonica Hz] [--inicio s] [--dur s]
Requiere: pip install essentia numpy scipy matplotlib   (y ffmpeg para mp3)"""
import argparse, json, sys, subprocess
from collections import Counter
import numpy as np
from scipy.ndimage import gaussian_filter1d, median_filter
from scipy.signal import find_peaks
SR, HOP = 44100, 441                      # un valor cada 10 ms
SV = ['S','r','R','g','G','M',"M'",'P','d','D','n','N']
JI = [0,111.7,203.9,315.6,386.3,498.0,590.2,702.0,813.7,884.4,1017.6,1088.3]

def carga(f, ini, dur):
    c = ['ffmpeg','-v','error','-ss',str(ini)] + (['-t',str(dur)] if dur else []) + ['-i',f,'-ac','1','-ar',str(SR),'-f','f32le','-']
    return np.frombuffer(subprocess.run(c, capture_output=True, check=True).stdout, np.float32).copy()

def melodia(x):
    import essentia, essentia.standard as es
    essentia.log.warningActive = False
    p, c = es.PredominantPitchMelodia(frameSize=2048, hopSize=HOP, sampleRate=SR, minFrequency=70, maxFrequency=900)(es.EqualLoudness()(x))
    return np.where(np.asarray(p) > 0, p, np.nan)

def tonica(x):
    import essentia.standard as es
    return float(es.TonicIndianArtMusic(minTonicFrequency=100, maxTonicFrequency=260)(x))

def suaviza(c):
    v = ~np.isnan(c); 
    if v.sum() < 5: return c
    i = np.arange(len(c)); y = median_filter(np.interp(i, i[v], c[v]), 7); y[~v] = np.nan
    return y

def notas(c, tol=35, minimo=0.15):
    """Notas estables: tramos a +-tol cents de un semitono durante al menos `minimo` s."""
    out, i, n = [], 0, len(c)
    k = np.where(np.isnan(c), 9999, np.round(np.nan_to_num(c)/100)).astype(int)
    ok = np.abs(np.nan_to_num(c) - k*100) <= tol
    while i < n:
        if k[i] == 9999 or not ok[i]: i += 1; continue
        j = i
        while j+1 < n and k[j+1] == k[i] and ok[j+1]: j += 1
        d = (j-i+1)*HOP/SR
        if d >= minimo: out.append((i*HOP/SR, d, int(k[i]), float(np.mean(c[i:j+1]))))
        i = j+1
    return out

def nombre(k):
    o = k//12; return ('.'*(-o) if o < 0 else '') + SV[k%12] + ('^'*o if o > 0 else '')

def andolan(c, minimo=0.5):
    """Oscilacion (1.5-8 Hz) dentro de una nota sostenida; exige un pico espectral dominante."""
    r, n, i = {}, len(c), 0
    k = np.where(np.isnan(c), 9999, np.round(gaussian_filter1d(np.nan_to_num(c), 12)/100)).astype(int)
    while i < n:
        if k[i] == 9999: i += 1; continue
        j = i
        while j+1 < n and k[j+1] == k[i] and abs(c[j+1]-100*k[i]) < 90: j += 1
        z = c[i+10:j-9]; w = len(z)
        if w*HOP/SR >= minimo:
            t = np.arange(w); z = z-np.polyval(np.polyfit(t, z, 1), t); a = np.sqrt(2)*np.std(z)
            Z = np.abs(np.fft.rfft(z*np.hanning(w), 4096))**2; f = np.fft.rfftfreq(4096, HOP/SR); b = (f>=1.5)&(f<=8)
            p = f[b][np.argmax(Z[b])]; pico = Z[np.abs(f-p) < 2/(w*HOP/SR)].sum()/Z.sum()
            r.setdefault(SV[k[i]%12], []).append((p, a) if a >= 12 and pico > .6 else None)
        i = j+1
    o = {}
    for s, v in r.items():
        q = [x for x in v if x]
        if len(q) >= 4 and len(q) >= .3*len(v): o[s] = dict(notas_que_oscilan=len(q), notas_largas=len(v), Hz=round(float(np.median([x[0] for x in q])),1), amplitud_cents=round(float(np.median([x[1] for x in q]))))
    return o

def motivos(N, hueco=0.6, nmin=3, nmax=6):
    fr, act, fin = [], [], None
    for t,d,k,_ in N:
        if fin is not None and t-fin > hueco and act: fr.append(act); act=[]
        if not act or act[-1] != k: act.append(k)
        fin = t+d
    if act: fr.append(act)
    C = Counter()
    for f in fr:
        for n in range(nmin, nmax+1):
            for i in range(len(f)-n+1): C[tuple(f[i:i+n])] += 1
    sel = []
    for g,v in sorted(C.items(), key=lambda q:(-q[1]*len(q[0]), -len(q[0]))):
        if v < 3: continue
        if any(set([g]) and any(h[i:i+len(g)]==g for i in range(len(h)-len(g)+1)) and v <= vv*1.2 for h,vv in sel): continue
        sel.append((g,v))
        if len(sel) == 12: break
    return fr, sel

def informe(c, base=None):
    c = suaviza(c); v = c[~np.isnan(c)]; N = notas(c)
    pc = np.mod(v, 1200); h = np.histogram(pc, 240, (0,1200))[0].astype(float); h = gaussian_filter1d(h, 2, mode='wrap'); h /= h.sum()
    dur = Counter(); af = {}
    for t,d,k,m in N: dur[k%12]+=d; af.setdefault(k%12, []).append((m-100*(k//12*12), d))
    T = sum(dur.values()) or 1
    sv = {SV[k]:{'peso_%':round(100*x/T,1),'cents':round(float(np.average([a for a,_ in af[k]],weights=[b for _,b in af[k]])),1),'justa':JI[k]} for k,x in sorted(dur.items()) if x/T>0.01}
    fr, mot = motivos(N)
    tr = Counter((N[i][2]%12, N[i+1][2]%12) for i in range(len(N)-1) if N[i][2]!=N[i+1][2] and N[i+1][0]-(N[i][0]+N[i][1])<0.6)
    sub = Counter(); baj = Counter()
    for i in range(len(N)-1):
        a,b = N[i][2],N[i+1][2]
        if N[i+1][0]-(N[i][0]+N[i][1])<0.6: (sub if b>a else baj)[b%12] += (a!=b)
    b = 10; q = max(1,len(c)//b)
    arco = [None if np.isnan(c[i*q:(i+1)*q]).all() else [round(float(x)) for x in np.nanpercentile(c[i*q:(i+1)*q],[10,50,90])] for i in range(b)]
    fin = Counter(f[-1]%12 for f in fr if len(f)>1)
    return dict(svaras=sv, llega_subiendo={SV[k]:n for k,n in sub.most_common()}, llega_bajando={SV[k]:n for k,n in baj.most_common()},
        reposos={SV[k]:n for k,n in fin.most_common(5)}, transiciones=[(SV[a]+'>'+SV[b],n) for (a,b),n in tr.most_common(12)],
        andolan=andolan(c), frases=len(fr), motivos=[(' '.join(map(nombre,g)),n) for g,n in mot], arco_cents_p10_p50_p90=arco), h, c, N

def dibuja(h, c, N, R, f):
    import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
    F,(a,b) = plt.subplots(2,1,figsize=(11,8)); t = np.arange(len(c))*HOP/SR
    a.plot(t,c,lw=.6,color='#1f4e79'); a.set_ylabel('cents sobre Sa'); a.set_xlabel('segundos')
    y0,y1 = np.nanpercentile(c,[.5,99.5]); ks=[k for k in range(int(y0//100),int(y1//100)+2) if SV[k%12] in R['svaras']]
    a.set_yticks([100*k for k in ks]); a.set_yticklabels([nombre(k) for k in ks]); a.grid(axis='y',alpha=.4); a.set_ylim(y0-100,y1+100)
    b.fill_between(np.arange(240)*5+2.5,h,color='#c0702a'); b.set_xticks([100*i for i in range(12)]); b.set_xticklabels(SV); b.set_yticks([]); b.set_title('Tiempo en cada altura (octavas plegadas)')
    F.tight_layout(); F.savefig(f,dpi=130)

if __name__ == '__main__':
    P = argparse.ArgumentParser(); P.add_argument('audio'); P.add_argument('--tonica',type=float); P.add_argument('--inicio',type=float,default=0); P.add_argument('--dur',type=float); A = P.parse_args()
    x = carga(A.audio,A.inicio,A.dur); s = A.tonica or tonica(x); c = 1200*np.log2(melodia(x)/s)
    R,h,c,N = informe(c); R = {'tonica_Hz':round(s,2), 'segundos':round(len(x)/SR,1), **R}
    print(json.dumps(R,ensure_ascii=False,indent=1)); dibuja(h,c,N,R,A.audio.rsplit('.',1)[0]+'_analisis.png')
