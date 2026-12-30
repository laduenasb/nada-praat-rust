import json,base64,csv
import numpy as np
def read(path):
    with open(path,encoding='utf8') as f:return json.load(f)
def write(path,rows):
    with open(path+'.csv','w',newline='',encoding='utf-8-sig') as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)
def arr(obj,k='c'):
    x=np.frombuffer(base64.b64decode(obj[k]),'u1' if k=='e' else '<i2')
    assert len(x)==obj['n']
    return x if k=='e' else np.where(x==-32000,np.nan,x/10.)
aliases={'Ajoy Chakravarty':'Ajoy Chakrabarty','Veena Saharabuddhe':'Veena Sahasrabuddhe','Mashkoor Khan':'Mashkoor Ali Khan'}
def data():
    for item in read('tabla.json'):
        i=item['medida'][:3]
        a,b,r=[read(d+'/'+item[k]) for d,k in [('medidas','medida'),('antigua','medida'),('referencia','autrim')]]
        assert a['n']==b['n']==r['n'] and r['paso']==.01
        yield i,aliases.get(item['musico'],item['musico']),item['raga'],a,b,r
def shift(x,k):
    y=np.roll(x,-k)
    if k>0:y[-k:]=np.nan
    if k<0:y[:-k]=np.nan
    return y
def valid(r):
    t=np.arange(r['n'])/100
    return np.logical_or.reduce([(t>=l)&(t<h) for l,h in r['valido']])
def offset(a,r):return 1200*np.log2(a['sa']/r['sa'])
def lag(a,r):
    c=arr(a)+offset(a,r)
    x=arr(r)
    idx=np.flatnonzero(valid(r)&(arr(a,'e')==1)&np.isfinite(c))[::3]
    idx=idx[(idx>15)&(idx<len(c)-16)]
    def loss(k):
        d=np.abs(c[idx]-x[idx+k])
        return np.nanmedian(d)
    scores={k:loss(k) for k in range(-15,16)}
    # Desfase fraccionario: interpolación lineal sólo entre muestras con altura.
    def exact(k):
        j=int(np.floor(k))
        u=k-j
        if u==0:return scores[j]
        return np.nanmedian(abs(c[idx]-((1-u)*x[idx+j]+u*x[idx+j+1])))
    k=round(100*r['desfase'],2)
    return min(scores,key=scores.get),exact(k),exact(-k),scores[0],min(scores.values())
if __name__=='__main__':
    for i,m,g,a,b,r in data():print(i,r['desfase'],*(round(float(v),2) for v in lag(a,r)),round(offset(a,r),2),round(offset(b,r),2))

