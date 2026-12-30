# SPDX-License-Identifier: GPL-3.0-or-later
"""Comprueba exclusivamente el análisis de cabeceras de external/mp3/mp3.cpp."""
from collections import Counter
from compara import EXE, ROOT, TMP, run

FOLDER = TMP / 'mp3'
FOLDER.mkdir(exist_ok=True)


def files():
    yield from sorted((ROOT/'atlas-raga/dist/Laboratorio').glob('*.mp3'))
    for version, factor in [(3,1),(2,2),(0,4)]:
        for freq, rate in enumerate([44100,48000,32000]):
            for mono in [0,1]:
                # Layer III, índice de tasa 9, side info y datos nulos.
                size = (144*128000 if version == 3 else 72*80000)//(rate//factor)
                frame = bytes([255,227+(version<<3),144+4*freq,192*mono])+bytes(size-4)
                for suffix, data in [('guard',frame*8+bytes(8)), ('corte',frame*8),
                                     ('id3',b'ID3'+bytes([4,0,0,0,0,0,5])+bytes(5)+frame*10)]:
                    path = FOLDER/f'mpeg_{version}_{freq}_{mono}_{suffix}.mp3'
                    path.write_bytes(data)
                    yield path
    for name, data in [('xing',b'Xing'), ('info',b'Info')]:
        frame = bytes.fromhex('fffb90c0')+bytes(413)
        f = FOLDER/(name+'.mp3')
        f.write_bytes(frame[:21]+data+bytes.fromhex('0000000100000008')+frame[33:]+frame*8)
        yield f
    f = FOLDER/'cambiocanal.mp3'
    f.write_bytes(frame*5 + (frame[:3]+bytes(414))*6)
    yield f


def compare(path):
    script = FOLDER/'info.praat'
    script.write_text(f'''Read from file: "{path}"
c = Get number of channels
n = Get number of samples
r = Get sampling frequency
writeInfoLine: c, " ", n, " ", round (r)
''',encoding='utf8',newline='\n')
    a = run([ROOT/'Praat.exe','--run','--utf8','--no-pref-files',script])
    b = run([EXE.with_name('mp3_info.exe'),path])
    if a.returncode and (not a.stderr or 'Crashing bug' in a.stderr or a.returncode not in (1,-1,0xffffffff)):
        return 'cierre',repr((a.returncode,a.stderr))
    if a.returncode:
        msg = a.stderr.split('Sound not read from sound file')[0].removeprefix('Error: ').strip()
        if b.returncode==1 and msg==b.stderr.strip():
            return 'error',repr(msg)
    if not a.returncode and not b.returncode and a.stdout==b.stdout and a.stderr==b.stderr:
        return 'igual',a.stdout.strip()
    return 'distinto',repr((a.stdout,a.stderr,b.stdout,b.stderr))


if __name__ == '__main__':
    counts = Counter()
    with (FOLDER/'resultados.tsv').open('w',encoding='utf8',newline='\n') as out:
        for path in files():
            status,detail = compare(path)
            print(path.name,status,detail,file=out,sep='\t',flush=True)
            counts[status] += 1
    print(counts)
