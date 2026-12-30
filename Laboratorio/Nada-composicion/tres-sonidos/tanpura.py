"""Nivel del bordon: cuanto baja el sonido cuando la voz calla en el alap (sin tabla). Videos sin reserva y Nada voz/bansuri."""
import sys,json,subprocess,glob,os,numpy as np
from audio import golpe,SR
R=os.path.abspath('../../..'); C={v['resultado'][:3]:v['archivo'] for v in json.load(open(R+'/Laboratorio/Nada-ragas/catalogo.json',encoding='utf8'))['videos']}
def niv(f,a,d):
    x=np.frombuffer(subprocess.run(['ffmpeg','-v','error','-ss',str(a),'-t',str(d),'-i',f,'-ac','1','-ar',str(SR),'-af','highpass=f=120,lowpass=f=3300','-f','f32le','-'],capture_output=True).stdout,np.float32)+1e-6
    n=len(x)//1600; T=20*np.log10(np.sqrt((x[:n*1600].reshape(n,-1)**2).mean(1))+1e-7); return np.percentile(T,[95,50,8])-np.percentile(T,95)
o=[]
for v in json.load(open('../juez/cache/real.json')):
    t=[q for q in v['tramos'] if q[2] in('alap','dhr-alap')]
    if v['reserva'] or not t: continue
    a,b,_=t[0]; o.append(niv(R+'/Videos de ragas/'+C[v['id']],a,min(60,b-a)))
o=np.array(o); print('videos',len(o),'mediana y silencio bajo la voz: ',np.median(o[:,1]).round(1),'|',np.median(o[:,2]).round(1),'[cuartiles',np.percentile(o[:,2],[25,75]).round(1),']')
for d in sys.argv[1:]:
    q=np.array([niv(f,0,60) for f in glob.glob(d+'/*.wav')]); print(os.path.basename(d),q.mean(0).round(1))
