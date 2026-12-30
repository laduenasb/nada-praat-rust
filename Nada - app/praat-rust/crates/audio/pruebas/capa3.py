# SPDX-License-Identifier: GPL-3.0-or-later
"""Comparación en memoria sin copiar ni reproducir audio. Una parte por archivo."""
from compara import ROOT, TMP, EXE
import struct
import subprocess
import sys

name = sys.argv[1]
assert name in ('bhairav','kamod','malkauns','yaman')
path = ROOT / 'atlas-raga/dist/Laboratorio' / (name+'.mp3')
script = TMP / (name+'.praat')
script.write_text(f'''id = Read from file: "{path}"
c = Get number of channels
n = Get number of samples
r = Get sampling frequency
writeInfoLine: c, " ", n, " ", round (r)
for j to c
    for i to n
        appendInfoLine: object[id,j,i] * 268435456
    endfor
endfor
''',encoding='utf8',newline='\n')
def lines(args):
    p = subprocess.run(args, capture_output=True, timeout=60)
    if p.stderr or p.returncode:
        raise RuntimeError((p.returncode,p.stderr[:500]))
    return p.stdout.splitlines()

a = lines([ROOT/'Praat.exe','--run','--utf8','--no-pref-files',script])
b = lines([EXE,path])
assert a[0] == b[0]
c,n,r = map(int,a[0].split())
assert len(a) == len(b) == c*n+1
first = last = count = 0
for i in range(1,len(a)):
    if struct.pack('>d',float(a[i])/268435456).hex().encode() != b[i]:
        if not first:
            first = i
        last = i
        count += 1
result = f'{name}\t{n*c-count}\t{count}\t{first}\t{last}'
print(result)
(TMP/(name+'.tsv')).write_text(result+'\n',encoding='utf8',newline='\n')
if count:
    sys.exit(1)
