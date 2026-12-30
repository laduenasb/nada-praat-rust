# SPDX-License-Identifier: GPL-3.0-or-later
"""Cuadros MPEG de capa III con cuádruplas de la tabla B de libMAD."""
from compara import TMP, bits, pack, compare
from collections import Counter
import sys


def frame(version, freq, mode, block, protected=False, free=False):
    lsf = version != 3
    rate = [44100,48000,32000][freq] // {3:1,2:2,0:4}[version]
    size = (72*80000 if lsf else 144*128000)//rate
    header = bytes([255,227+(version<<3)-protected,4*freq+(0 if free else 144),64+16*mode])
    side = '0'*(10 if lsf else 20)
    main = ''
    for i in range(2 if lsf else 4):
        quad = '00000101' * (12 if i%2 == 0 else 1)
        side += bits(len(quad),12)+bits(0,9)+bits(177+i,8)+bits(0,9 if lsf else 4)
        side += ('1'+bits(2 if block==4 else block,2)+bits(block>=3,1)+'0'*19 if block else '0'*23)
        side += bits(1,2 if lsf else 3)
        main += quad
    crc = 65535
    for v in header[2:]+pack(side):
        crc ^= v<<8
        for _ in range(8):
            crc = ((crc<<1) ^ (32773 if crc&32768 else 0)) & 65535
    return (header+(crc.to_bytes(2,'big') if protected else b'')+pack(side+main)).ljust(size,b'\0')


def cases(v):
    for f in range(3):
        for m in range(4):
            for block in [0,1,2,3,4]:
                yield f'mpeg{f}_{m}_{block}',frame(v,f,m,block)*4+bytes(8)
    x = frame(v,0,2,0,True)
    yield 'mpegcrc',x*6+bytes(8)
    yield 'mpegbadcrc',x*2+x[:4]+bytes(2)+x[6:]+x*3+bytes(8)
    yield 'mpegfree',frame(v,0,2,0,free=True)*6+bytes(8)
    yield 'mpegjunk',x*3+b'junk'+x*4
    yield 'mpegcut',x*5+x[:13]


v = int(sys.argv[1])
folder = TMP/f'estereo{v}'
folder.mkdir(exist_ok=True)
counts = Counter()
with (folder/'resultados.tsv').open('w',encoding='utf8',newline='\n') as out:
    for name,data in cases(v):
        status,n,detail = compare(folder,name,data)
        counts[status] += 1
        counts['muestras'] += n
        print(name,status,n,detail,sep='\t',file=out,flush=True)
print(v,counts)
