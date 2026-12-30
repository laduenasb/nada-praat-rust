import sys,os;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from banco_rs import *
R=json.load(open(S+'rs/ida_ref.json'));c=np.array(R['c']);e=np.array(R['e'])
for i in('trazo','bansuri','sarangi','veena'):
    D=med(S+'rs/ida_'+i+'.wav',S+'rs/ida.json',R['sa']);n=min(len(c),D['n']);best=None
    for lag in range(-3,8):
        k=np.arange(20,n-20);z=(e[k]>0)&(D['e'][k+lag]==1);d=np.abs(D['c'][k+lag]-c[k])[z];q=(np.median(d),lag,np.percentile(d,90),100*np.mean(d<20),z.sum()/(e[k]>0).sum(),np.median((D['c'][k+lag]-c[k])[z]));best=min(best or q,q)
    s=np.array([np.ptp(c[max(0,k-7):k+8])<20 for k in range(n)]);k=np.arange(20,n-20);z=(e[k]>0)&(D['e'][k+best[1]]==1)&s[k];ds=np.abs(D['c'][k+best[1]]-c[k])[z]
    print('%-8s error mediano %.1f c, 90%% bajo %.0f c, <20c %.0f%% | en notas quietas mediano %.1f, 90%% %.1f | sesgo %.1f | retraso %d ms | comparable %.0f%%'%(i,best[0],best[2],best[3],np.median(ds),np.percentile(ds,90),best[5],best[1]*10,100*best[4]))
