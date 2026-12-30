# SPDX-License-Identifier: GPL-3.0-or-later
"""Ogg Vorbis por partes. Los archivos locales sólo se leen."""
from compara import ROOT, EXE, TMP, run, bits
import sys, struct
from collections import Counter

part = sys.argv[1]
folder = TMP / ('vorbis_'+part)
folder.mkdir(exist_ok=True)
example = ROOT/'Laboratorio/praat-fuente/dwtest/Example_vorbis_audio.ogg'


from ogg import page


def setup():
    fields = [(0,8),(0x564342,24),(1,16),(1,24),(0,2),(0,5),(0,4),
              (0,6),(0,16),(0,6),(1,16),(0,5),(0,2),(5,4),
              (0,6),(1,16),(0,24),(32,24),(31,24),(0,6),(0,8),(0,4),
              (0,6),(0,16),(0,4),(0,24),(0,6),(0,41),(1,1)]
    s = ''.join(bits(x,n)[::-1] for x,n in fields)
    return b'\5vorbis'+int(s[::-1],2).to_bytes((len(s)+7)//8,'little')


def stream(ch=1,rate=8000,block=6,n=4,trim=0,serial=7):
    info = b'\1vorbis'+struct.pack('<IBIiiiBB',0,ch,rate,0,0,0,17*block,1)
    return (page(0,2,0,[info],serial)+page(1,0,0,[b'\3vorbis'+bytes(8)+b'\1',setup()],serial)
            +page(2,4,((n-1)<<block)//2-trim,[bytes(1)]*n,serial))


def floor0(order, kind):
    fields = [(0,8),(0x564342,24),(1,16),(1,24),(0,2),(0,5),(2,4),
              ((788<<21)+1,32),(0,32),(0,6),(0,6),(0,16),
              (0,6),(0,16),(order,8),(8000,16),(16,16),(6,6),(80,8),(0,4),(0,8),
              (0,6),(kind,16),(0,24),(32,24),(31,24),(0,6),(0,8),(1,4),(0,8),
              (0,6),(0,16),(0,4),(0,24),(0,6),(0,41),(1,1)]
    s = ''.join(bits(x,n)[::-1] for x,n in fields)
    book = b'\5vorbis'+int(s[::-1],2).to_bytes((len(s)+7)//8,'little')
    return (stream()[:58]+page(1,0,0,[b'\3vorbis'+bytes(8)+b'\1',book])
            +page(2,4,96,[bytes([v*2])+bytes(12) for v in (1,2,3,4)]))


def files():
    if part=='floor0':
        for order in [1,2,3,4,7,8]:
            for kind in range(3):
                f=folder/f'floor{order}_{kind}.ogg'
                f.write_bytes(floor0(order,kind))
                yield f
        return
    if part.startswith('tramo'):
        yield sorted((ROOT/'Audios').glob('*.ogg'))[int(part[5:])]
    elif part=='local':
        yield example
        yield from sorted((ROOT/'Audios').glob('*.ogg'))
    elif part=='ejemplo':
        yield example
    else:
        x=stream()
        cases = [('base',x),('estereo',stream(2,44100,8)),('min',stream(1,1,6,2,31)),
                 ('max',stream(3,192000,13,2)),('cadena',x+stream(serial=8)),
                 ('canales',stream(0)),('tasa',stream(rate=0)),('bloque',stream(block=5))]
        for i in [30,58,80,110,len(x)-1]:
            cases += [('corte'+str(i),x[:i]),('crc'+str(i),x[:i]+bytes([x[i]^1])+x[i+1:])]
        for name,data in cases:
            f=folder/(name+'.ogg')
            f.write_bytes(data)
            yield f


def check(f):
    script=folder/'leer.praat'
    code=f"""id = Read from file: "{f}"
c = Get number of channels
n = Get number of samples
r = Get sampling frequency
writeInfoLine: c, " ", n, " ", round (r)
"""
    pcm=part not in ('local','info')
    if part.startswith('tramo'):
        code+="""for j to c
    for k to 3
        start = floor ((n - 4096) * (k-1) / 2)
        for i from start+1 to start+4096
            appendInfoLine: object[id,j,i]
        endfor
    endfor
endfor
"""
    elif pcm:
        code+="""for j to c
    for i to n
        appendInfoLine: object[id,j,i]
    endfor
endfor
"""
    script.write_text(code,encoding='utf8',newline='\n')
    a=run([ROOT/'Praat.exe','--run','--utf8','--no-pref-files',script])
    b=run([EXE.with_name('vorbis.exe'),f]+([part] if pcm else []))
    if a.returncode:
        if not a.stderr or 'Crashing bug' in a.stderr or a.returncode not in (1,-1,0xffffffff):
            return 'cierre',0,repr((a.returncode,a.stderr))
        msg=a.stderr.split('Sound not read from Ogg Vorbis file')[0].removeprefix('Error: ').strip()
        if b.returncode==1 and msg==b.stderr.strip():
            return 'error',0,repr(msg)
        return 'distinto',0,repr((msg,b.stdout[:100],b.stderr))
    aa=a.stdout.splitlines()
    bb=b.stdout.splitlines()
    if aa[:1]!=bb[:1] or len(aa)!=len(bb) or a.stderr!=b.stderr:
        return 'distinto',0,repr((aa[:1],bb[:1],a.stderr,b.stderr))
    bad=0
    first=''
    for i in range(1,len(aa)):
        if struct.pack('>d',float(aa[i])).hex()!=bb[i]:
            if not bad:
                first=str((i,aa[i],struct.unpack('>d',bytes.fromhex(bb[i]))[0]))
            bad+=1
    return ('muestras' if bad else 'igual'),len(aa)-1-bad,repr((aa[0],bad,first))


counts=Counter()
with (folder/'resultados.tsv').open('w',encoding='utf8',newline='\n') as out:
    for path in files():
        status,n,detail=check(path)
        print(path.name,status,n,detail,sep='\t',file=out,flush=True)
        counts[status]+=1
        counts['muestras']+=n
print(counts)
