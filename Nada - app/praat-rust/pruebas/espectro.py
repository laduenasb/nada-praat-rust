import sys,pathlib, tempfile, subprocess, wave
p=pathlib.Path(__file__).resolve().parent
root=p.parents[2]
exe='D:/Rust/obra/nada-praat/release/examples/contraste.exe'
with tempfile.TemporaryDirectory() as temp:
    wav=pathlib.Path(temp)/'muestra.wav'
    raw=wav.with_suffix('.pcm')
    out=wav.with_suffix('.txt')
    for name,fs,ch in [('Lalit',44100,1),('Bibhas',48000,2)]:
        source=next((root/'Videos de ragas'/name).glob('*.mp4'))
        subprocess.run(['ffmpeg','-v','error','-ss','45','-i',source,'-t','0.2','-ac',str(ch),'-ar',str(fs),'-f','s16le','-y',raw],check=True)
        with wave.open(str(wav),'wb') as f:
            f.setparams((ch,2,fs,0,'NONE','')); f.writeframes(raw.read_bytes())
        for title in ['Gaussian','square (rectangular)','Hamming (raised sine-squared)','Bartlett (triangular)','Welch (parabolic)','Hanning (sine-squared)']:
            kind=title.split()[0].lower()
            subprocess.run([root/'Praat.exe','--run','--utf8','--no-pref-files',p/'espectro.praat',wav,title,out],check=True)
            vals=list(map(float,out.read_text().splitlines()[3:]))
            nt,nf=int(vals[2]),int(vals[7])
            ref=[nt,nf,vals[4],vals[3],vals[9],vals[8]]
            b=list(map(float,subprocess.check_output([exe,raw,str(fs),str(ch),'100','0','yes',kind]).split()))
            assert len(b)==6+nt*nf and len(vals)==10+nt*nf
            assert max(abs(x-y) for x,y in zip(ref,b))<1e-10,(ref,b[:6])
            error=max(abs(vals[10+j*nt+i]-b[6+i*nf+j]) for i in range(nt) for j in range(nf))
            print(name,kind,nt,nf,error,flush=True)
            if '--diag' in sys.argv:
                frames=[i for i in range(nt) if any(abs(vals[10+j*nt+i]-b[6+i*nf+j])>1e-9 for j in range(nf))]
                print(ref[2],b[2],len(frames),frames[:6])
            else: assert error<1e-9
