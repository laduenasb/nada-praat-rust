# SPDX-License-Identifier: GPL-3.0-or-later
"""Ogg Opus por partes. Los archivos locales sólo se leen."""
from compara import ROOT, EXE, TMP, run, bits
import sys, struct
from collections import Counter

part = sys.argv[1]
folder = TMP / ('opus_'+part)
folder.mkdir(exist_ok=True)
example = ROOT/'Laboratorio/praat-fuente/dwtest/Example_opus_audio.ogg'


from ogg import page


def stream(ch=1,rate=48000,skip=312,version=1,family=0,mapping=b'',serial=1,
           gp=3840,tags=b'OpusTags'+bytes(8),audio=b'\xf8\xff\xfe',n=4,gain=0):
    head=b'OpusHead'+struct.pack('<BBHIhB',version,ch,skip,rate,gain,family)+mapping
    return page(0,2,0,[head],serial)+page(1,0,0,[tags],serial)+page(2,4,gp,audio if isinstance(audio,list) else [audio]*n,serial)


def files():
    if part=='ejemplo':
        yield example
        return
    if part=='cortos':
        for fs in range(3):
            for i,ms in enumerate([10,20,40,60]):
                for size in [5,10,15,20]:
                    packet=bytes([fs*32+i*8])+bytes(size)
                    f=folder/f'corto{fs}_{ms}_{size}.ogg'
                    f.write_bytes(stream(audio=packet,skip=0,n=1,gp=ms*48))
                    yield f
        return
    if part=='estereo':
        for fs in range(3):
            for i,ms in enumerate([10,20,40,60]):
                for ch in [1,2]:
                    for seed in [0,91]:
                        packet=bytes([fs*32+i*8+4])+bytes((seed*j)%256 for j in range(1,16))
                        f=folder/f'estereo{fs}_{ms}_{ch}_{seed}.ogg'
                        f.write_bytes(stream(ch=ch,audio=packet,skip=0,n=2,gp=ms*96))
                        yield f
        return
    if part=='fundido':
        for fs,sizes in enumerate([[15,18,35,52],[16,19,36,54],[23,26,50,75]]):
            for i,(ms,size) in enumerate(zip([10,20,40,60],sizes)):
                packet=bytes([fs*32+i*8])+bytes(size)+bytes([255,254])
                f=folder/f'fundido{fs}_{ms}.ogg'
                f.write_bytes(stream(audio=packet,skip=0,n=2,gp=ms*96))
                yield f
        return
    if part in ('variados','filtro','transitorios'):
        import random
        for lm in range(4):
            for seed in range(12):
                rng=random.Random(seed+lm*12)
                size=[6,13,29,63][seed%4]
                first={'variados':0,'filtro':128,'transitorios':112}[part]
                packet=bytes([224+lm*8,first+rng.randrange(12)])+rng.randbytes(size-1)
                f=folder/f'{part}{lm}_{seed}.ogg'
                f.write_bytes(stream(audio=packet,skip=0,n=2,gp=240<<lm))
                yield f
        return
    if part in ('dos','mezcla','duohibrido','duplicado'):
        import random
        for cfg in range(4):
            for seed in range(12):
                size=[4,10,20,40,80,120][seed%6]
                hybrid=part=='duohibrido'
                toc=(96 if hybrid else 224)+8*cfg+(0 if part=='duplicado' else 4)
                packet=bytes([toc])+(bytes(size) if seed<6 else random.Random(seed).randbytes(size))
                f=folder/f'{part}{cfg}_{seed}.ogg'
                n=480<<(cfg%2) if hybrid else 120<<cfg
                f.write_bytes(stream(ch=1 if part=='mezcla' else 2,audio=packet,skip=0,n=2,gp=2*n))
                yield f
        return
    if part=='hibrido':
        import random
        for cfg in range(4):
            for seed in range(12):
                size=[8,22,35,48,65,90][seed%6]
                packet=bytes([96+cfg*8])+(bytes(size) if seed<6 else random.Random(seed).randbytes(size))
                f=folder/f'hibrido{cfg}_{seed}.ogg'
                f.write_bytes(stream(audio=packet,skip=0,n=2,gp=960<<(cfg%2)))
                yield f
        return
    if part=='ruido':
        import random
        for ch in (1,2):
            for lm in range(4):
                for seed in range(4):
                    toc=bytes([224+8*lm+4*(ch-1)])
                    c=toc+random.Random(seed+10).randbytes(40)
                    packets=[c,c]+([toc]*7 if seed%2==0 else [toc,c,toc])+[c]
                    f=folder/f'ruido{ch}_{lm}_{seed}.ogg'
                    f.write_bytes(stream(ch=ch,audio=packets,skip=0,gp=len(packets)*(120<<lm)))
                    yield f
        return
    if part=='salida':
        import random
        for ch in (1,2):
            for seed in range(8):
                c=bytes([248+4*(ch-1)])+random.Random(seed).randbytes(40)
                for j,target in enumerate([bytes([72])+bytes(26),bytes([120])+bytes(45)]):
                    f=folder/f'salida{ch}_{seed}_{j}.ogg'
                    f.write_bytes(stream(ch=ch,audio=[c,c,target,target],skip=0,gp=3840))
                    yield f
        return
    if part in ('plc','plcdos'):
        import random
        ch=1 if part=='plc' else 2
        for fs in range(3):
            for ms in (10,20):
                for seed in range(8):
                    toc=bytes([fs*32+8*(ms==20)+4*(ch-1)])
                    c=toc+(random.Random(seed).randbytes(15) if seed else bytes(15))
                    packets=[c,c,toc]+[toc]*(seed%2)+[c]
                    f=folder/f'{part}{fs}_{ms}_{seed}.ogg'
                    f.write_bytes(stream(ch=ch,audio=packets,skip=0,gp=len(packets)*ms*48))
                    yield f
        return
    if part in ('entrada','plchibrido'):
        import random
        for ch in (1,2):
            for cfg in range(4):
                for seed in range(6):
                    rng=random.Random(seed)
                    toc=bytes([96+8*cfg+4*(ch-1)])
                    h=toc+rng.randbytes(64)
                    n=480<<(cfg%2)
                    if part=='entrada':
                        n=960
                        h=bytes([72 if seed%2==0 else 120])+rng.randbytes(16 if seed%2==0 else 64)
                        c=bytes([224+cfg*8])+rng.randbytes(40)
                        packets=[h,h,c,c]
                        gp=n*2+(240<<cfg)
                    else:
                        packets=[h,h,toc,h]
                        gp=4*n
                    f=folder/f'{part}{ch}_{cfg}_{seed}.ogg'
                    f.write_bytes(stream(ch=ch,audio=packets,skip=0,gp=gp))
                    yield f
        return
    if part=='perdidas':
        import random
        for ch in (1,2):
            for lm in range(4):
                for seed in range(6):
                    rng=random.Random(seed)
                    toc=bytes([224+8*lm+4*(ch-1)])
                    c=toc+rng.randbytes(40)
                    packets=[c,c,toc]+[toc]*(seed%3)+[c]
                    f=folder/f'perdidas{ch}_{lm}_{seed}.ogg'
                    f.write_bytes(stream(ch=ch,audio=packets,skip=0,gp=len(packets)*(120<<lm)))
                    yield f
        return
    if part=='cambios':
        import random
        for ch in (1,2):
            for seed in range(6):
                rng=random.Random(seed)
                c=bytes([248])+rng.randbytes(64)
                h=bytes([120])+rng.randbytes(80)
                s=bytes([72])+bytes(26)
                r=bytes([72])+bytes(80)
                z=bytes([248,255,254])
                for j,packets in enumerate([[c,z,c],[s,h,s],[h,s,h],[r,c,c],[c,r,s]]):
                    f=folder/f'cambios{ch}_{seed}_{j}.ogg'
                    f.write_bytes(stream(ch=ch,audio=packets,skip=0,gp=2880))
                    yield f
        return
    if part=='pulsos':
        for lm in range(4):
            for bw in range(4):
                for size in [5,10,20,40]:
                    packet=bytes([128+bw*32+lm*8])+bytes(size)
                    f=folder/f'pulsos{lm}_{bw}_{size}.ogg'
                    f.write_bytes(stream(audio=packet,skip=0,n=2,gp=240<<lm))
                    yield f
        return
    if part=='celt':
        for lm in range(4):
            for bw in range(4):
                for size in [2,3,4]:
                    packet=bytes([128+bw*32+lm*8])+bytes(size)
                    f=folder/f'celt{lm}_{bw}_{size}.ogg'
                    f.write_bytes(stream(audio=packet,skip=0,n=1,gp=120<<lm))
                    yield f
        return
    if part=='silk':
        for fs in range(3):
            for i,ms in enumerate([10,20,40,60]):
                packet=bytes([fs*32+i*8])+bytes(80)
                f=folder/f'silk{fs}_{ms}.ogg'
                f.write_bytes(stream(audio=packet,skip=0,n=2,gp=ms*96))
                yield f
        return
    if part=='info':
        yield example
    x=stream()
    cases = [('base',x),('estereo',stream(2,44100)),('min',stream(skip=3839)),
             ('tasa',stream(rate=0)),('recorte',stream(gp=1000)),
             ('inicio',stream(gp=5000)),('cadena',x+stream(serial=2)),
             ('cambiocanal',x+stream(ch=2,serial=2)),('cambiotasa',x+stream(rate=44100,serial=2)),
             ('tres',stream(ch=3,family=1,mapping=bytes([2,1,0,1,2]),audio=b'\xfc\2\xff\xfe\xf8\xff\xfe'))]
    if part=='ganancia':
        cases=[(f'g{gain}_{ch}',stream(ch=ch,gain=gain)) for ch in (1,2)
               for gain in (-32768,-4096,-256,-1,1,256,4096,32767)]
    if part=='paquetes':
        cases=[]
        for i,packet in enumerate([b'\xf9'+b'\xff\xfe'*2,b'\xfa\2'+b'\xff\xfe'*2,
                 b'\xfb\3'+b'\xff\xfe'*3,b'\xfb\x83\2\2'+b'\xff\xfe'*3,
                 b'\xfb\x42\4'+b'\xff\xfe'*2+bytes(4)]):
            cases.append(('paquete'+str(i),stream(skip=0,gp=1920,n=1,audio=packet)))
    if part=='info':
        cases += [('canales',stream(0)),('canales3',stream(3)),('version',stream(version=16)),
                  ('familia',stream(family=255)),('familia2',stream(family=2)),
                  ('mapa',stream(family=1)),('skip',stream(skip=5000)),
                  ('tags',stream(tags=b'OpusTags')),('tipo',stream(tags=b'BadTags!'))]
        for i in [40,47,60,90,len(x)-1]:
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
    b=run([EXE.with_name('opus.exe'),f]+([part] if pcm else []))
    if a.returncode:
        if not a.stderr or 'Crashing bug' in a.stderr or a.returncode not in (1,-1,0xffffffff):
            return 'cierre',0,repr((a.returncode,a.stderr))
        msg=a.stderr.split('Sound not read from Ogg Opus file')[0].removeprefix('Error: ').strip()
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
        counts['con_diferencias' if status=='muestras' else status]+=1
        counts['muestras']+=n
print(counts)
