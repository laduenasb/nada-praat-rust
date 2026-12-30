"""Create source index and reproducible weighted progress reports. No media retrieval."""
import math, csv, json, base64, re, collections
from pathlib import Path
root = Path(__file__).resolve().parents[2]
p = root/'Laboratorio/Nada-ragas'
ui = root/'Nada - app/ui'
def read(file):
    return json.loads(file.read_text(encoding='utf-8-sig'))
def csvfile(name,rows):
    with (p/name).open('w',encoding='utf-8-sig',newline='') as f:
        w = csv.DictWriter(f,fieldnames=rows[0].keys())
        w.writeheader()
        w.writerows(rows)
def sa_stats(rows):
    good=[x for x in rows if x['estado']=='ok']
    return dict(n=len(good),absoluto_50=sum(abs(x['diferencia_cents'])<=50 for x in good),
                modulo_50=sum(abs(x['clase_cents'])<=50 for x in good))
def stats(q):
    n=sum(q.values())
    m=n-q[0]
    return dict(segundos=n/100, medidos_s=m/100, sin_traza_s=q[0]/100, firme_s=q[1]/100,
                dudoso_s=q[2]/100, discrepa_s=q[3]/100, cobertura_pct=round(100*m/n,3) if n else '',
                firme_sobre_medidos_pct=round(100*q[1]/m,3) if m else '')
catalog=read(p/'catalogo.json')['videos']
sources=read(p/'fuentes.json')
streams=read(p/'streams.json')
ragas={a['n'].replace('Lalita sohini','Lalita sohni'):a for a in read(ui/'ragas.json')}
ragas['Kambhoji']=dict(u='jhinjhoti',hora='',notas='')
def norm(s):
    return re.sub('[^a-z]','',s.lower()).replace('chakravarty','chakrabarty').replace('saharabuddhe','sahasrabuddhe').replace('mashkoorkhan','mashkooralikhan')
guide=dict(line.split('\t') for line in (ui/'escucha.tsv').read_text(encoding='utf-8-sig').splitlines() if line)
ejes=list(map(int,(p/'sa-eje.txt').read_text(encoding='utf-8-sig').split()))
assert len(ejes)==len(catalog)==112 and set(guide)==set(ragas)
index={}
groups=collections.defaultdict(collections.Counter)
totals=collections.Counter()
unique=collections.Counter()
seen={}
rows=[]
cues=[]
# Las fichas cuentan el tiempo con el reloj dibujado bajo la gráfica. Los vídeos llevan antes una cabecera:
# hay que sumarla para ir al instante correcto del archivo (pruebas/reloj_fichas.py).
CABECERA=3.1
def al_video(texto):
    def uno(m):
        s=int(m[1])*60+int(m[2])+round(CABECERA)
        return '%d:%02d'%(s//60,s%60)
    return re.sub(r'(\d+):(\d\d)',uno,texto)
def cue_video(c):
    a,b,tags=c
    return [round(a+CABECERA,2),round(b+CABECERA,2),tags]
for item,eje in zip(catalog,ejes):
    file=item['archivo']
    folder,name=file.split('/')
    r=ragas[folder]
    slug=r['u']
    source=sources[slug]
    artist=name.split('_-_')[1].split(' (')[0]
    candidates=[x for x in source['videos'] if norm(x['performance by'])==norm(artist) and (not x.get('parte') or x['parte'] in name)]
    assert len(candidates)==1,(file,candidates)
    x=candidates[0]
    info=streams[file]
    seconds=float(next(t['duration'] for t in info['streams'] if t['codec_type']=='audio'))
    assert any(t['codec_type']=='video' for t in info['streams'])
    sha=info['sha256']
    copy=seen.get(sha,'')
    seen[sha]=file
    terms=source.get('conceptos',[])
    topics=[k for k,v in [('oscilación','oscillat'),('deslizamiento','glid'),('reposo','resting'),('énfasis','emphasi'),('ornamento','grace'),('omisión','omit|avoid'),('versiones o escuelas','variet|version|variant|school')] if any(re.match(v,t) for t in terms)]
    label=x.get('tal','')
    if label.startswith('Dhrupad'): label+=' · revisar ciclo en la fuente'
    index[file]=dict(sha256=sha,question=al_video(guide[folder]),sa=eje,slug=slug,artist=x['performance by'],form=x.get('composition',x.get('parte','')),tal=label,
        cues=[cue_video(c) for c in x['times']],cabecera=CABECERA,vimeo=x['vimeo'],duration=round(seconds,2),topics=topics,duplicate=bool(copy),time=r['hora'],scale=r['notas'])
    out=p/'medidas'/item['resultado']
    err='pendiente'
    q=collections.Counter()
    sa=''
    states=b''
    if out.exists():
        try:
            m=read(out)
            if m.get('error'): raise ValueError(m['error'])
            raw=base64.b64decode(m['e'],validate=True)
            if len(raw)!=m['n'] or max(raw)>3 or abs(seconds-len(raw)/100)>1:
                raise ValueError('duración o estados inconsistentes')
            states=raw
            sa=m['sa']
            q.update(states)
            err=m.get('praat') or 'ok'
        except Exception as ex:
            err=str(ex)
    totals.update(q)
    if not copy:unique.update(q)
    groups[folder].update(q)
    delta=1200*math.log2(sa/eje) if sa else None
    bad=0
    for a,b,tags in x['times']:
        a0,b0=a,b
        a,b,_=cue_video((a,b,tags))
        end=b if b>a else a+10
        valid=0<=a<seconds and a<=b<=seconds+0.1
        bad+=not valid
        cues.append(dict(archivo=file,vimeo=x['vimeo'],inicio_ficha=a0,fin_ficha=b0,inicio_video=a,fin_video=b,temas=' '.join(tags),vinculo='propuesto' if valid else 'revisar tiempo',**stats(collections.Counter(states[int(round(a*100)):int(round(end*100))] if valid else b''))))
    rows.append(dict(raga=folder,archivo=file,estado=err,resultado=item['resultado'],audio_s=round(seconds,3),Sa_estimado_Hz=sa,Sa_eje_Hz=eje,
        diferencia_cents=round(delta,2) if delta is not None else '',clase_cents=round((delta+600)%1200-600,2) if delta is not None else '',
        pregunta=guide[folder],**stats(q),fuente=source['url'],remision='https://autrimncpa.wordpress.com/kambhoji/' if folder=='Kambhoji' else '',
        interprete=x['performance by'],forma=index[file]['form'],tal=label,vimeo=x['vimeo'],pistas=len(x['times']),revisar_tiempos=bad,
        temas=' · '.join(topics),copia_de=copy))
(ui/'autrim.json').write_text(json.dumps(index,ensure_ascii=False,separators=(',',':')),encoding='utf8')
csvfile('seguimiento.csv',rows)
csvfile('pasajes.csv',cues)
summary=[]
for folder,q in groups.items():
    these=[v for v in rows if v['raga']==folder]
    summary.append(dict(raga=folder,archivos=len(these),completos=sum(v['estado']=='ok' for v in these),**stats(q),fuente=these[0]['fuente']))
csvfile('ragas.csv',summary)
res=dict(Sa_todos=sa_stats(rows),Sa_unicos=sa_stats([x for x in rows if not x['copia_de']]),archivos=len(rows),unicos=len(seen),duracion_s=round(sum(x['audio_s'] for x in rows),2),por_estado=dict(collections.Counter(v['estado'] for v in rows)),
         todos=stats(totals),sin_copias=stats(unique),ragas_completos=sum(x['completos']==x['archivos'] for x in summary),
         referencias=len(set(x['vimeo'] for x in rows)),marcas=len(cues),revisar=sum(x['revisar_tiempos'] for x in rows))
(p/'resumen.json').write_text(json.dumps(res,indent=2),encoding='utf8')
print(res)
