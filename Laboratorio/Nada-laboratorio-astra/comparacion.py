"""Ejecutar con python comparacion.py desde el directorio del módulo."""
from pathlib import Path
import array, math, os, random, subprocess, wave
root = Path(__file__).resolve().parent
os.chdir(root)
os.environ.update(CARGO_HOME=r'D:\Rust\cargo', RUSTUP_HOME=r'D:\Rust\rustup',
                  CARGO_TARGET_DIR=str(root/'target'))
os.environ['PATH'] = r'D:\Rust\cargo\bin;' + os.environ['PATH']
tmp = root/'target'/'laboratorio'
tmp.mkdir(parents=True, exist_ok=True)
praat = root.parents[1]/'Praat.exe'
subprocess.run(['cargo','build','--offline','--release','-j','3','--example','medir'],check=True)
pi = math.pi
def resonador(x,h,b,fs):
    r = math.exp(-pi*b/fs)
    a = 2*r*math.cos(2*pi*h/fs)
    u = v = 0
    for i,y in enumerate(x):
        x[i] = a*u-r*r*v+y
        v,u = u,x[i]

def sintetizar(nombre,fs):
    n=fs*2
    x=[0.5*math.sin(2*pi*220.3*i/fs) for i in range(n)]
    if nombre == 'barrido':
        x=[0.5*math.sin(2*pi*(110*i/fs+75*(i/fs)**2)) for i in range(n)]
    if nombre == 'ruido':
        rng=random.Random(79)
        noise=[rng.gauss(0,1) for _ in x]
        g=math.sqrt(sum(v*v for v in x)/sum(v*v for v in noise)/100)
        x=[v+g*w for v,w in zip(x,noise)]
    if nombre in ('vocal','pulsos'):
        x=[0.]*n
        j=0
        while j<n:
            k=j//(fs//100)
            if nombre=='pulsos':
                x[j]=0.7*(1+0.05*(-1)**k)
                j+=int(fs/100)+(-1)**k*4
            else:
                x[j]=1.
                j+=fs//100
        if nombre=='vocal':
            for h,b in zip((500,1500,2500,3500,4500),(65,90,120,150,200)):
                resonador(x,h,b,fs)
            for i in range(1,n):
                x[i]+=math.exp(-100*pi/fs)*x[i-1]
            g=0.8/max(map(abs,x))
            x=[v*g for v in x]
    return x

script = """Read from file: "senal.wav"
snd = selected("Sound")
power = Get power: 0, 0
db = 10*log10(power)
pitch = To Pitch (ac): 0.01, 75, 15, "no", 0.03, 0.45, 0.01, 0.35, 0.14, 600
f0 = Get quantile: 0.1, 1.9, 0.5, "Hertz"
f1 = Get value at time: 0.5, "Hertz", "Linear"
f2 = Get value at time: 1.5, "Hertz", "Linear"
selectObject: snd
harm = To Harmonicity (ac): 0.01, 75, 0.1, 4.5
hnr = Get mean: 0.1, 1.9
selectObject: snd
fmobj = To Formant (burg): 0.01, 5, 5000, 0.025, 50
for i from 1 to 4
    fm[i] = Get quantile: i, 0.1, 1.9, "Hertz", 0.5
endfor
selectObject: snd
pp = To PointProcess (periodic, cc): 75, 600
jit = Get jitter (local): 0, 0, 0.0008, 0.02, 1.3
rap = Get jitter (rap): 0, 0, 0.0008, 0.02, 1.3
plusObject: snd
shim = Get shimmer (local): 0, 0, 0.0008, 0.02, 1.3, 1.6
apq = Get shimmer (apq3): 0, 0, 0.0008, 0.02, 1.3, 1.6
writeInfoLine: f0," ",db," ",f1," ",f2," ",hnr," ",fm[1]," ",fm[2]," ",fm[3]," ",fm[4]," ",jit," ",rap," ",shim," ",apq
"""
(tmp/'medir.praat').write_text(script,encoding='ascii')
def medir(nombre,fs,bench=False):
    y=sintetizar(nombre,fs)
    pcm=array.array('h',(round(v*32767) for v in y))
    if bench: pcm*=30
    with wave.open(str(tmp/'senal.wav'),'wb') as wav:
        wav.setparams((1,2,fs,0,'NONE',''))
        wav.writeframes(pcm.tobytes())
    nada=subprocess.check_output([root/'target/release/examples/medir.exe',str(fs)],cwd=tmp,text=True)
    if bench: return
    r=subprocess.run([praat,'--run',tmp/'medir.praat'],cwd=tmp,timeout=20,capture_output=True)
    if r.returncode: raise RuntimeError(r.stderr.decode('utf-16-le'))
    def parse(line):
        return [float('nan') if 'undefined' in v else float(v) for v in line.split()]
    return parse(nada),parse(r.stdout.decode('utf-16-le'))

for name,fs,items in [
    ('tono',48000,[(0,220.3),(1,10*math.log10(0.125))]),
    ('barrido',48000,[(2,185),(3,335)]),
    ('ruido',48000,[(4,20)]),
    ('vocal',10000,[(5,500),(6,1500),(7,2500),(8,3500)]),
    ('pulsos',20000,[(9,0.04),(10,0.04*2/3),(11,0.10),(12,0.10*2/3)])]:
    a,b=medir(name,fs)
    for i,truth in items:
        print(name, 'F0 dBFS t0.5 t1.5 HNR F1 F2 F3 F4 jitter RAP shimmer APQ3'.split()[i],
              f'{truth:.6f} | {a[i]:.6f} ({a[i]-truth:+.6f}) | {b[i]:.6f} ({b[i]-truth:+.6f})',flush=True)
medir('tono',48000,True)

medir('tono',96000,True)
