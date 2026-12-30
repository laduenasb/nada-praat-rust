import sys,glob,numpy as np,subprocess,os
for d in sys.argv[1:]:
    o=[]
    for f in glob.glob(d+'/*.wav'):
        x=np.frombuffer(subprocess.run(['ffmpeg','-v','error','-i',f,'-ac','1','-f','f32le','-'],capture_output=True).stdout,np.float32); o.append((abs(x).max(),20*np.log10(x.std()+1e-9),100*np.mean(abs(x)>.8)))
    print(os.path.basename(d),'pico %.2f · rms %.1f dB · muestras saturadas %.2f %%'%tuple(np.mean(o,0)))
