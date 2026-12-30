import pathlib, tempfile, wave, math, struct, subprocess, sys
p=pathlib.Path(__file__).resolve().parent
root=p.parents[2]
exe=pathlib.Path('D:/Rust/obra/nada-praat/release/examples/contraste.exe')
def run(args):
    r=subprocess.run(args,capture_output=True,timeout=60)
    if r.returncode:raise RuntimeError(r.stderr.decode('utf8','replace'))
    return [tuple(map(float,s.split())) for s in r.stdout.decode('utf-8-sig').splitlines() if s.strip()]
with tempfile.TemporaryDirectory() as d:
    path=pathlib.Path(d)
    wav=path/'test.wav'
    raw=path/'test.pcm'
    for name,fs,ch,lo,step,mean in [('silencio',8000,1,100,0,'yes'),('tono',44100,1,75,0,'yes'),('opuestos',48000,2,100,0.01,'no'),('dc',16000,2,139,0.005,'yes'),('Lalit',44100,1,100,0,'yes'),('Bibhas',48000,2,100,0.01,'yes')]:
        if name in ('Lalit','Bibhas'):
            source=next((root/'Videos de ragas'/name).glob('*.mp4'))
            subprocess.run(['ffmpeg','-v','error','-ss','45','-i',source,'-t','8','-ac',str(ch),'-ar',str(fs),'-f','s16le','-y',raw],check=True)
        else:
            with raw.open('wb') as f:
                for k in range(fs):
                    y=0 if name=='silencio' else int(12000*math.sin(2*math.pi*219*k/fs))
                    f.write(struct.pack('<h',y))
                    if ch==2:f.write(struct.pack('<h',(5000 if name=='dc' else 0)-y))
        with wave.open(str(wav),'wb') as w:
            w.setparams((ch,2,fs,0,'NONE',''));w.writeframes(raw.read_bytes())
        a=run([root/'Praat.exe','--run','--utf8','--no-pref-files',p/'original.praat',wav,str(lo),str(step),mean])
        print(name,len(a),a[0],flush=True)
        if '--original' in sys.argv:continue
        b=run([exe,raw,str(fs),str(ch),str(lo),str(step),mean])
        assert len(a)==len(b)>0,(len(a),len(b))
        dt=max(abs(x[0]-y[0]) for x,y in zip(a,b))
        dv=max(abs(x[1]-y[1]) for x,y in zip(a,b))
        print('max_s',dt,'max_dB',dv,flush=True)
        bad=[(i,x,y) for i,(x,y) in enumerate(zip(a,b)) if abs(x[1]-y[1])>=1e-8]
        if bad:print(len(bad),bad[:2])
        if '--diagnose' not in sys.argv:assert dt<1e-12 and dv<1e-8
