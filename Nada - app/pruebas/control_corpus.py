"""Audit denominators and propose a reproducible listening sample, not ground truth."""
import base64, csv, json, random, statistics
from collections import Counter
from pathlib import Path
root=Path(__file__).resolve().parents[2]
p=root/'Laboratorio/Nada-ragas'
def read(k):
    return json.loads((p/k).read_bytes())
def table(k):
    with (p/k).open(encoding='utf-8-sig',newline='') as f:
        return list(csv.DictReader(f))
rows=table('seguimiento.csv')
assert len(rows)==112 and len(set(v['archivo'] for v in rows))==112
assert len(set(v['raga'] for v in rows))==85
assert len(read('fuentes.json'))==85
assert len(set(v['vimeo'] for v in rows))==111
meta=read('catalogo.json')['videos']
assert [a['archivo'] for a in meta]==[a['archivo'] for a in rows]
assert sum(len(a['videos']) for a in read('fuentes.json').values())==111
picks=[]
total=Counter()
unique=Counter()
rng=random.Random(850112)
copies={}
for v,a in zip(rows,meta):
    file=root/'Videos de ragas'/v['archivo']
    assert file.stat().st_size==a['bytes'] and int(file.stat().st_mtime)==a['modificado']
    if v['estado']!='ok':
        continue
    raw=read('medidas/'+v['resultado'])
    assert raw.get('praat') is None and not raw.get('error')
    e=base64.b64decode(raw['e'],validate=True)
    assert len(e)==raw['n'] and max(e)<=3
    for key,width in [('f',1),('a',2),('c',2)]:
        assert len(base64.b64decode(raw[key],validate=True))==len(e)*width
    total.update(e)
    assert abs(sum(float(v[k]) for k in ['sin_traza_s','firme_s','dudoso_s','discrepa_s'])-len(e)/100)<.001
    if v['copia_de']:
        if (p/'medidas'/copies[v['copia_de']]).exists():
            print('Coincidencia exacta de clases en la copia',read('medidas/'+copies[v['copia_de']])['e']==raw['e'])
        continue
    copies[v['archivo']]=v['resultado']
    unique.update(e)
    for j in range(0,len(e)-999,1000):
        q=Counter(e[j:j+1000])
        cat='firme' if q[1]>=850 else 'sin traza' if q[0]>=700 else 'discrepancias' if q[3]>=100 else 'dudosa' if q[2]>=200 else 'mixta'
        picks.append(dict(archivo=v['archivo'],interprete=v['interprete'],inicio=j//100,fin=j//100+10,
                          grupo=cat,firme=q[1],dudosa=q[2],discrepancias=q[3],sin_traza=q[0],fuente=v['fuente'],anotacion_independiente='pendiente'))
rng.shuffle(picks)
chosen=[]
for cat in ['firme','dudosa','discrepancias','sin traza','mixta']:
    artists=set()
    for item in picks:
        if item['grupo']!=cat or item['interprete'] in artists or any(x['archivo']==item['archivo'] for x in chosen):continue
        chosen.append(item)
        artists.add(item['interprete'])
        if len(artists)==6:break
with (p/'muestra-revision.csv').open('w',encoding='utf-8-sig',newline='') as f:
    w=csv.DictWriter(f,fieldnames=chosen[0].keys());w.writeheader();w.writerows(chosen)
print('Muestra pendiente',len(chosen))
res=read('resumen.json')
for label,q in [('todos',total),('sin_copias',unique)]:
    assert round(sum(q.values())/100,2)==res[label]['segundos']
    assert round(100*q[1]/(sum(q.values())-q[0]),3)==res[label]['firme_sobre_medidos_pct']
    print(label,'cuadros',dict(q),'porcentajes sobre el total',[round(q[k]*100/sum(q.values()),3) for k in range(4)])
cases=[v for v in rows if not v['copia_de'] and v['estado']=='ok']
print('Mediana de desviación absoluta en cents',statistics.median(abs(float(v['diferencia_cents'])) for v in cases))
print('Desacuerdos por clase',[(v['raga'],round(float(v['clase_cents']))) for v in cases if abs(float(v['clase_cents']))>50])
print('Saltos de octava',[(v['raga'],round(float(v['diferencia_cents']))) for v in cases if abs(float(v['clase_cents']))<=50<abs(float(v['diferencia_cents']))])
assert len(chosen)==30 and len(cases)==111, 'Análisis todavía incompleto'
