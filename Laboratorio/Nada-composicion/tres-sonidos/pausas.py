"""Nivel que queda en los silencios de la voz (centro del hueco) bajo el nivel cantado, 120-3300 Hz. node pausas.cjs carpetas...; python pausas.py"""
import json,subprocess,numpy as np
from concurrent.futures import ThreadPoolExecutor as E
def f(p):
    x=np.frombuffer(subprocess.run(['ffmpeg','-v','error','-ss',str(p['a']),'-t',str(p['b']-p['a']),'-i',p['wav'],'-vn','-ac','1','-ar','16000','-af','highpass=f=120,lowpass=f=3300','-f','f32le','-'],capture_output=True).stdout,np.float32)
    n=min(len(x)//160,len(p['v']))
    if n<3000: return None
    e=(x[:n*160].reshape(n,160)**2).mean(1)+1e-12; v=np.frombuffer(p['v'][:n].encode(),np.uint8)==49; r=10*np.log10(np.median(e[v]))
    g=[10*np.log10(np.median(e[int(a*100)+10:int(b*100)-10])) for a,b in p['s'] if b*100-10<n and b-a>.4]; return p['n'],np.median(g)-r if len(g)>2 else np.nan
with E(6) as ex: R=[x for x in ex.map(f,json.load(open('pausas.tmp.json'))) if x]
for n in dict.fromkeys(x[0] for x in R):
    v=np.array([x[1] for x in R if x[0]==n]); v=v[~np.isnan(v)]; print(f"{n:8} n {len(v)} silencio bajo la voz: {np.median(v):.1f} dB [{np.percentile(v,25):.1f} a {np.percentile(v,75):.1f}]")
