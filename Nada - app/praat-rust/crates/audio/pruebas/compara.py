# SPDX-License-Identifier: GPL-3.0-or-later
"""FLAC sintéticos creados a mano según external/flac/flac_stream_encoder_framing.c.
Compara cada muestra por sus 64 bits, incluidos los ceros con signo.
"""
import os, struct, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[5]
TMP = Path('D:/Nada-pruebas/astra-audio')
EXE = Path(os.environ['CARGO_TARGET_DIR']) / 'release/examples/leer.exe'


def crc(data, width):
    r = 0
    for x in data:
        r ^= x << (width - 8)
        for _ in range(8):
            poly = 7 if width == 8 else 0x8005
            r = (r << 1) ^ (poly if r & (1 << (width-1)) else 0)
    return data + (r % (1 << width)).to_bytes(width // 8)


def bits(x, n):
    return format(x % (1 << n), f'0{n}b') if n else ''


def pack(s):
    s += '0' * (-len(s) % 8)
    return int(s, 2).to_bytes(len(s)//8)


def stream(frames, n=16, b=16, c=1, rate=44100, samples=None, extra=b''):
    if samples is None:
        samples = len(frames) * n
    info = bits(n, 16)*2 + '0'*48 + bits(rate, 20) + bits(c-1, 3) + bits(b-1, 5)
    meta = bytes([0 if extra else 128, 0, 0, 34]) + pack(info + bits(samples, 36)) + bytes(16)
    return b'fLaC' + meta + extra + b''.join(frames)


def frame(sub, n=16, assignment=0, number=0, rate=0, precision=0, variable=False):
    size = 6 if n <= 256 else 7
    h = bytes([255, 248+variable, size*16+rate, assignment*16+precision*2])
    h += chr(number).encode() + (n-1).to_bytes(size-5)
    h += {12: bytes([44]), 13: bytes.fromhex('ac44'), 14: bytes.fromhex('113a')}.get(rate,b'')
    return crc(crc(h,8) + pack(sub),16)


def raw(b, n=16, wasted=0, seed=0):
    width = b-wasted
    values = [0, -1, 1, -(1 << (width-1)), (1 << (width-1))-1, 123456+seed, -18, seed]
    return bits(2+bool(wasted),8) + bits(1,wasted) + ''.join(bits(values[i%8],width) for i in range(n))


def pred(order, lpc, method, escape=False, n=64):
    s = bits((31+order if lpc else 8+order)*2,8)
    s += ''.join(bits(i-3,16) for i in range(order))
    if lpc:
        s += bits(4,4) + bits(3,5) + bits(4,5) + bits(-1,5)*(order-1)
    s += bits(method,2) + bits(1,4)
    for p in range(2):
        k = (0 if p == 0 else 3) + 14*method
        if escape:
            s += '1'*(4+method) + bits(5*p,5)
        else:
            s += bits(k,4+method)
        for i in range(order if p == 0 else 0, n//2):
            v = (i*7)%11-5
            u = 2*abs(v)-(v<0)
            s += bits(v,5*p) if escape else '0'*(u>>k)+'1'+bits(u,k)
    return s


def encoded(part):
    import hashlib
    import random
    rng = random.Random(7004)
    if part == 'bloques':
        settings = [(n, 2, 16, 44100) for n in (4095,4096,4097,8193)]
    elif part == 'float':
        settings = [(51, 3, b, 22050) for b in [16,24,32]]
    elif part == 'modelos':
        settings = [(257,c,b,r) for b in [8,16,24,32]
                    for c,r in [(1,1),(2,192000),(8,655350)]]
    else:
        settings = [(n,1,16,r) for n,r in zip(
            (1,2,3,4,5,8,9,16,17,31,32,191,192,255,256,257,512,576,1024,1152,2048,2304),
            (8000,16000,22050,24000,32000,44100,48000,88200,96000,176400,192000,
             12000,44101,44110,65535,65540,254000,48000,44100,48000,32000,44100))]
    for n,c,b,r in settings:
        lim = 1 << (b-1)
        modes = ['ruido','constante','rampa','lp'] if part=='modelos' else ['mixto']
        for mode in modes:
            name = f'{mode}_{n}_{c}_{b}_{r}'
            pcm = []
            for i in range(n):
                for j in range(c):
                    if part == 'float':
                        v = [-99999,-65537,-65536,-3,-1,0,1,3,65534,65535,99999][(i+j)%11]
                    elif mode == 'constante':
                        v = [-lim,lim-1,0,1][j%4]
                    elif mode == 'ruido':
                        v = rng.randrange(-lim,lim)
                    elif mode == 'rampa':
                        v = (i+j)%(2*lim)-lim
                    elif mode == 'lp':
                        v = ((i%4)-2)*(lim//4)+j
                    else:
                        v = ((i*i)%65536)-32768+j if i%7 else -32768
                        v = min(32767,v)
                    pcm.append(v)
            proc = subprocess.run([EXE.with_name('codifica.exe'),str(c),str(r),str(b),
                                   str(int(part=='float'))],capture_output=True,check=True,
                                  input=struct.pack(f'<{len(pcm)}i',*pcm))
            if part=='float':
                rounded = [(abs(v)+1)//2 * (-1 if v<0 else 1) for v in pcm]
                assert int(proc.stderr) == sum(not -32768<=v<=32767 for v in rounded)
                pcm = [min(32767,max(-32768,v)) for v in rounded]
            reference = b''.join(v.to_bytes(b//8,'little',signed=True) for v in pcm)
            assert hashlib.md5(reference).digest() == proc.stdout[26:42], name
            yield name,proc.stdout


def layers(layer):
    for version in (3,2):
        for mode in (0,1,3):
            channels = 1 if mode==3 else 2
            rate = 44100 if version==3 else 22050
            bitrate = (256000 if version==3 else 128000) if layer==1 else (128000 if version==3 else 64000)
            size = 4*(12*bitrate//rate) if layer==1 else 144*bitrate//rate
            if layer==1:
                widths = [4]*32
            elif version==2:
                widths = [4]*4+[3]*7+[2]*19
            elif channels==1:
                widths = [4]*11+[3]*12+[2]*7
            else:
                widths = [4]*11+[3]*12+[2]*4
            for grouped in (False,True):
                active = (0,5)
                alloc = 1 if grouped else 2
                bound = 4 if mode==1 else 32
                header = bytes([255,225+(version<<3)+2*(4-layer),128,mode<<6])
                s = ''.join(bits(alloc if i in active else 0,w)*(channels if i<bound else 1)
                            for i,w in enumerate(widths))
                if layer==2:
                    s += bits(2,2)*len(active)*channels
                s += ''.join(bits(10+ch+i,6) for i in active for ch in range(channels))
                for g in range(12):
                    for i in active:
                        for ch in range(channels if i<bound else 1):
                            v = g+i+ch
                            if layer==1:
                                s += bits(v,alloc+1)
                            elif grouped:
                                s += bits(v,5)
                            elif version==3 and i==0:
                                s += ''.join(bits(v+j,3) for j in range(3))
                            else:
                                s += bits(v,7)
                frame = (header+pack(s)).ljust(size,bytes(1))
                assert len(frame)==size
                yield f'mpeg{layer}_{version}_{mode}_{int(grouped)}',frame*4+bytes(8)


def cases(part):
    if part in ('capa1','capa2'):
        yield from layers(int(part[-1]))
    if part in ('bloques','modelos','tasas','float'):
        yield from encoded(part)
    if part == 'pcm':
        for b, code in [(8,1),(16,4),(24,6),(32,7)]:
            for c in [1,2,3,4,5,6,7,8]:
                sub = ''.join(raw(b,seed=i) for i in range(c))
                yield f'pcm{b}_{c}', stream([frame(sub, assignment=c-1,precision=code)],b=b,c=c)
            for a in [8,9,10]:
                side = bits(2,8) + ''.join(bits(x,b+1) for x in [0,-1,1,-3]*4)
                base = bits(0,8) + bits(0,b)
                yield f'stereo{b}_{a}', stream([frame(side+base if a==9 else base+side,assignment=a)],b=b,c=2)
            for w in [1,b-1]:
                yield f'wasted{b}_{w}', stream([frame(raw(b,wasted=w))],b=b)
            yield f'constant{b}', stream([frame(bits(0,8)+bits(-1,b))],b=b)
        for r in range(15):
            yield f'rate{r}',stream([frame(raw(16),rate=r)])
        yield 'metadata',stream([frame(raw(16))],extra=bytes.fromhex('81000003000000'))
        yield 'wide',stream([frame(raw(16,257),257)],257)
        yield 'variable',stream([frame(raw(16),number=2048,variable=True)])
    if part == 'pred':
        for lpc in [False,True]:
            for order in range(1 if lpc else 0,33 if lpc else 5):
                for method,esc in [(0,False),(1,False),(0,True),(1,True)]:
                    sub = pred(order,lpc,method,esc)
                    yield f'pred{int(lpc)}_{order}_{method}_{int(esc)}',stream([frame(sub,64)],64)
    if part == 'rotos':
        good = frame(raw(16))
        valid = stream([good])
        for n in [16,20,33,41,42,43,44,47,49,50,60,len(valid)-1]:
            yield f'corte{n}',valid[:n]
        yield 'cero',stream([good],samples=0)
        yield 'hz0',stream([good],rate=0)
        for b in [12,20]:
            yield f'bps{b}',stream([frame(raw(b))],b=b)
        for j in [0,1,2,3,4,5,6,7,9,39,40,41]:
            x = bytearray(good)
            x[j] ^= 1
            yield f'roto{j}',stream([x])
        yield 'hueco',stream([good,frame(raw(16),number=2)],samples=48)
        yield 'basura',stream([b'xyz'+good])
        yield 'cortefinal',stream([good,frame(raw(16),number=1)[:-3]])


def run(args):
    return subprocess.run(args,capture_output=True,encoding='utf8',timeout=25)


def compare(folder,name,data):
    f = folder / (name+('.mp3' if name.startswith('mpeg') else '.flac'))
    f.write_bytes(data)
    script = folder / 'leer.praat'
    script.write_text(f'''Read from file: "{f}"
c = Get number of channels
n = Get number of samples
r = Get sampling frequency
writeInfoLine: c, " ", n, " ", round (r)
for j to c
    for i to n
        x = Get value at sample number: j, i
        appendInfoLine: x
    endfor
endfor
''',encoding='utf8',newline='\n')
    a = run([ROOT/'Praat.exe','--run','--utf8','--no-pref-files',script])
    b = run([EXE,f])
    if a.returncode and (not a.stderr or 'Crashing bug' in a.stderr or a.returncode not in (1, -1, 0xffffffff)):
        return 'cierre',0,repr((a.returncode,a.stderr))
    if a.returncode:
        msg = a.stderr.split('Sound not read from sound file')[0].removeprefix('Error: ').strip()
        if b.returncode==1 and msg==b.stderr.strip():
            return 'error',0,repr(msg)
    elif not b.returncode:
        lines = a.stdout.splitlines()
        expected = lines[:1]+[struct.pack('>d',float(x)).hex() for x in lines[1:]]
        got = b.stdout.splitlines()
        if expected==got and a.stderr==b.stderr:
            return 'igual',len(got)-1,repr(a.stderr)
        if expected!=got:
            return 'muestras',0,repr((expected[:8],got[:8]))
    return 'distinto',0,repr((a.returncode,a.stderr,b.returncode,b.stderr,a.stdout[:50]))


if __name__ == '__main__':
    from collections import Counter
    part = sys.argv[1]
    folder = TMP / part
    folder.mkdir(exist_ok=True,parents=True)
    counts = Counter()
    with (folder/'resultados.tsv').open('w',encoding='utf8',newline='\n') as out:
        for name,data in cases(part):
            status,n,detail = compare(folder,name,data)
            counts[status] += 1
            counts['muestras_iguales'] += n
            print(name,status,n,detail,sep='\t',file=out,flush=True)
    print(part,counts)
