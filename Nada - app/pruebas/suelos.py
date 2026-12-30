import sys,os;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from banco_rs import *
D='C:/Users/Usuario/Downloads/';W=S+'rs/w_';fs=[]
for n,f,sa,t in(('bhat',D+'Raga Bhatiyar Pandit Jasraj Album Raga By Sunrise Music Today.mp3',139,120),('malk','../Audios/Rag_Malkauns_-_NCERT.ogg',131.2,200),('lalit','../Audios/Rag_Lalit_-_NCERT.ogg',131.6,60),('yam',D+'download.mp3',104.3,900),('rap',D+'download (4).mp3',147.5,300)):
    subprocess.run(['ffmpeg','-v','error','-y','-ss',str(t),'-t','90','-i',f,'-ac','1',W+n+'.wav']);fs.append((n,W+n+'.wav',sa))
for su in('s,60,110','s','60','50,60,110'):
    os.environ['NADA_SUELOS']=su
    a=[med(f,S+'rs/w.json',sa)['coinciden'] for n,f,sa in fs];R=list(T(3).map(uno,sorted(glob.glob(B+'*.json'))));m=np.nanmean([o for _,o,_ in R],0);print('%-26s'%su,'reales',a,'banco cubre %.1f acierta %.1f | medias %.0f'%(m[0],m[1],m[3]),flush=True)
