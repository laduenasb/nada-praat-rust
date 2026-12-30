"""Locate candidate Hz labels in the left margin. Humans read the digits."""
from pathlib import Path
import json, subprocess,sys
root=Path(__file__).resolve().parents[2]
p=root/'Laboratorio/Nada-ragas'
videos=json.loads((p/'catalogo.json').read_text(encoding='utf-8-sig'))['videos']
def frame(file,t):
    return subprocess.check_output(['ffmpeg','-v','error','-ss',str(t),'-i',root/'Videos de ragas'/file,'-frames:v','1','-vf','crop=100:480:0:200,format=gray','-f','rawvideo','-'])
def sheet(ids,t=45,full=False):
    result=[]
    for i in ids:
        img=frame(videos[i-1]['archivo'],t)
        h=[sum(x<95 for x in img[j*100+22:j*100+63]) for j in range(480)]
        y=max(range(20,460),key=lambda j:sum(h[j-5:j+6]))
        result.append(img if full else img[(y-20)*100:(y+20)*100])
    cols=min(len(ids),10)
    subprocess.run(['ffmpeg','-v','error','-f','rawvideo','-s','100x'+('480' if full else '40'),'-pix_fmt','gray','-i','-','-vf',f'tile={cols}x{(len(ids)+cols-1)//cols}:padding=2','-frames:v','1','-y',p/f'ejes-{ids[0]}-{t}.png'],input=b''.join(result),check=True)
if __name__=='__main__':
    sheet(list(range(1,11)),45,True)
    sheet(list(range(1,113)))
