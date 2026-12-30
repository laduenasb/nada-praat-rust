# SPDX-License-Identifier: GPL-3.0-or-later
"""Archivos de prueba que se fabrican al vuelo: sonidos sintéticos, tablas y etiquetas inventadas con la forma de Xwaves, Buckeye, TIMIT, Kiel y CGN.
La referencia de Praat se guarda por el texto del guion: si cambia el contenido de un archivo, hay que cambiarle el nombre."""
import gzip, math, struct
def onda(n, fs, f=200.0): return [int(12000 * math.sin(2 * math.pi * f * i / fs) + 3000 * math.cos(2 * math.pi * 3.7 * f * i / fs)) for i in range(n)]
def wav(n, fs=16000):
    d = struct.pack(f'<{n}h', *onda(n, fs))
    return b'RIFF' + struct.pack('<I', 36 + len(d)) + b'WAVEfmt ' + struct.pack('<IHHIIHH', 16, 1, 1, fs, 2 * fs, 2, 16) + b'data' + struct.pack('<I', len(d)) + d
def rejilla(T, gradas):
    r = f'File type = "ooTextFile"\nObject class = "TextGrid"\n\n0\n{T}\n<exists>\n{len(gradas)}\n'
    for n, v in gradas: r += f'"IntervalTier"\n"{n}"\n0\n{T}\n{len(v)}\n' + ''.join(f'{a}\n{b}\n"{t}"\n' for a, b, t in v)
    return r
def gz(t): return gzip.compress(t.encode(), 9, mtime=0)
CGN = '''<?xml version="1.0"?>
<!DOCTYPE ttext SYSTEM "ttext.dtd">
<ttext ref="fn000001">
  <tau ref="fn000001.1" s="N00001" tb="0.100" te="0.600">
    <tw ref="fn000001.1.1" tb="0.150" te="0.300" x="1" w="hallo"/>
    <tw ref="fn000001.1.2" tb="0.150" te="0.300" x="1" w="wereld"/>
    <tw ref="fn000001.1.3" tb="0.350" te="0.600" x="1" w="ge&euml;n"/>
  </tau>
  <tau ref="fn000001.2" s="N00002" tb="0.500" te="0.900">
    <tw ref="fn000001.2.1" tb="0.500" te="0.900" x="1" w="caf&eacute;s"/>
  </tau>
</ttext>
'''
def haz(d):
    def pon(n, x):
        p = d / n; p.parent.mkdir(parents=True, exist_ok=True); x = x.encode() if isinstance(x, str) else x
        if not p.exists() or p.read_bytes() != x: p.write_bytes(x)
    # tablas y textos
    pon('t1.csv', 'a,b,c\n1,2.5,uno\n"x ""y"" z","3,4",\n-7,,tres\n'); pon('t2.csv', 'a,b\r\n1,2\r\n3,4'); pon('t3.csv', 'a,b\n1,2,3\n4,5\n'); pon('t4.csv', ''); pon('t5.csv', 'a,b\n1\n'); pon('t6.csv', 'a,"b\n1,2\n')
    pon('t1.scsv', 'a;b;c\n1;2,5;"u;no"\nñ;é;\n'); pon('t1.tsv', 'a\tb\tc\n1\t2 5\t"uno"\n\t\t\n'); pon('t2.tsv', 'solo\n'); pon('t1.tab', 'a b  c\n 1 2\t3\n x y z\n'); pon('t2.tab', 'a b\n1 2 3\n'); pon('t3.tab', '\n')
    pon('h1.txt', 'a b c\nr1 1 2 3\nr2 4 5e-1 -6\n'); pon('h2.txt', '1 2\n3 4\n'); pon('h3.txt', ''); pon('h4.txt', 'a b\nr1 1 2 3 4 5\n')
    pon('m1.txt', '1 2 3\n4 5.5 -6e2\n'); pon('m2.txt', '1 2 3\n4 5\n'); pon('m3.txt', 'x y\n'); pon('m4.txt', '')
    pon('l1.txt', 'uno\ndos palabras\n\nñandú'); pon('l2.txt', 'uno\r\ndos\r\n'); pon('l3.txt', '')
    pon('a1.raw', bytes(range(256)) * 4); pon('a2.raw', b'\x01'); pon('a3.raw', b''); pon('a4.raw', b'\x55\xaa\x01')
    pon('carpeta/b.txt', 'dos\n'); pon('carpeta/a.txt', 'uno\n'); pon('carpeta/c10.wav', wav(20)); pon('carpeta/c9.wav', wav(10)); pon('carpeta/sub/x.txt', 'x'); pon('carpeta/sub2/y.txt', 'y')
    # Xwaves
    pon('x1.lab', 'signal x1\nnfields 1\n#\n 0.10 121 h#\n 0.25 121 aa ; nota\n 0.30 121 s\n')
    pon('x2.lab', 'signal x2\nnfields 2\nseparator /\n#\n0.10 121 a/b\n0.25 -1 c / d\n0.25 121 e/f\n\n0.4 121 g\n')
    pon('x3.lab', 'signal x3\n0.1 121 a\n'); pon('x4.lab', '#\n0.1,121 a\n'); pon('x5.lab', 'nfields 0\n#\n'); pon('x6.lab', '#\n'); pon('x7.lab', '#\n0.3 121 a\n0.2 121 b\n'); pon('x8.lab', '#\n-0.1 121 a\n0 121 b\n0.2 121x b\n'); pon('x9.lab', '#\n;a\n0.2 1 b\n;c\n')
    # Buckeye
    pon('bu1.wav', wav(8000)); pon('bu1.phones', 'signal bu1\n#\n 0.1 121 SIL\n 0.2 122 ae;*\n 0.35 122 s\n 0.5 121 SIL\n')
    pon('bu1.words', 'signal bu1\n#\n 0.1 121 <SIL>\n 0.35 122 as; ae z; ae s; IN\n 0.5 121 <SIL>; S; ; \n; NULL\n'); pon('bu1.log', 'signal bu1\n#\n 0.2 121 <EXT-as>\n 0.5 121 <X>\n')
    pon('bu2.wav', wav(800)); pon('bu2.phones', '#\n'); pon('bu3.aif', wav(800)); pon('bu4', b'x')
    # TIMIT
    pon('ti1.wav', wav(8000)); pon('ti1.phn', '0 1600 h#\n1600 3200 sh\n3200 5000 iy\n5000 8000 h#\n'); pon('ti1.wrd', '1600 3000 she\n2800 5000 had\n5000 5000 a\n5200 6000 b\n'); pon('ti1.txt', '0 8000 She had a b.\n')
    pon('ti2.wav', wav(800)); pon('ti2.phn', '100 200 aa\n150 300 iy\n'); pon('ti3.phn', '100 100 aa\n'); pon('ti4.phn', '0 100 h#\n100 220 zz\n220 300 ax-h\n'); pon('ti5.phn', '0 100 h#\n100 220 ax-h\n220 300 HH\n'); pon('ti6.wrd', '30 100 hola\n120 220 que tal\n'); pon('ti7.phn', '-1 100 h#\n100 220 ax-h\n')
    # Kiel
    kiel = 'cabecera\n' + 'x' * 520 + '\noend\nhend\n'
    pon('k01be1.wav', wav(8000)); pon('k01be1.s1h', kiel + '     100 #c: 0.0062\n    1600 ##a 0.1 resto\n    1600 $b 0.1\n    3200 $c 0.2\n    5000 #. 0.31\n')
    pon('k01be5.wav', wav(8000)); pon('k01be5.s1h', kiel + '     100 #c: 0.0062\n     100 ##a 0.1 resto\n    1600 $b_c 0.1\n    3200 $c 0.2\n    5000 #. 0.31\n'); pon('k01be2.wav', wav(800)); pon('k01be2.s1h', kiel); pon('k01be3.s1h', kiel + '0 a\n'); pon('k01be4.wav', wav(800)); pon('k01be4.s1h', 'corto'); pon('kiel.wav', wav(800))
    # CGN
    g = [('N00001', [(0, 0.2, 'ja'), (0.2, 0.5, 'nee.')]), ('N00002', [(0, 0.5, '')])]
    a = [('N00001', [(0, 0.2, 'ja'), (0.2, 0.5, 'nee')]), ('N00001_FON', [(0, 0.2, 'ja'), (0.2, 0.5, 'ne')])]
    pon('data/audio/wav/comp-a/nl/fn000001.wav', wav(8000)); pon('data/annot/text/ort/comp-a/nl/fn000001.ort.gz', gz(rejilla(0.5, g))); pon('data/annot/text/awd/comp-a/nl/fn000001.awd.gz', gz(rejilla(0.5, a))); pon('data/annot/text/fon/comp-a/nl/fn000001.fon.gz', gz(rejilla(0.5, g[:1])))
    pon('data/audio/wav/comp-a/vl/fv000002.wav', wav(800)); pon('data/annot/text/ort/comp-a/vl/fv000002.ort.gz', gz(rejilla(0.5, g))); pon('data/annot/text/awd/comp-a/vl/fv000002.awd.gz', gz(rejilla(0.6, a)))
    pon('data/audio/wav/comp-a/nl/fn000003.wav', wav(800)); pon('data/audio/wav/comp-a/xx/fn000001.wav', wav(800)); pon('fn000001.wav', wav(800))
    pon('c1.skp', CGN); pon('c2.skp', CGN.replace('tb="0.500" te="0.900">', 'tb="0.900" te="0.900">')); pon('c3.skp', CGN.replace('&eacute;', '&zcaron;')); pon('c4.skp', CGN.replace('s="N00002"', 's="N00001"')); pon('c5.skp', CGN.replace('w="hallo"', 'w="ja"').replace('w="wereld"', 'v="wereld"'))
    # corpus: el de CGN es la carpeta «data» de arriba; además, uno sin datos de hablantes y uno con la forma de TIMIT
    col = [f'c{i}' for i in range(1, 19)]; col[4] = 'ID'; col[16] = 'eduReg'
    fila = lambda i, r: '\t'.join([str(k) for k in range(4)] + [i] + ['x'] * 11 + [r, 'z']) + '\n'
    pon('data/meta/text/speakers.txt', '\t'.join(col) + '\n' + fila('N00001', 'regN2c') + fila('N00002', 'regN1a') + fila('N00003', 'regB'))
    pon('data/audio/wav/comp-c/nl/fn000009.wav', wav(800)); pon('data/annot/text/ort/comp-c/nl/fn000009.ort.gz', gz(rejilla(0.5, [('N00003', [(0, 0.5, 'c')]), ('COMMENT', [(0, 0.5, '')])]))); pon('data/annot/text/awd/comp-c/nl/fn000009.awd.gz', gz(rejilla(0.5, g[:1])))
    pon('cg2/data/audio/wav/comp-a/nl/fn000003.wav', wav(800)); pon('cg3/data/audio/wav/otra/x.txt', 'x'); pon('cg4/data/x.txt', 'x')
    r = lambda t: '0 1600 h#\n1600 3200 sh\n3200 5000 iy\n5000 8000 h#\n' if t == 'phn' else '1600 5000 she\n' if t == 'wrd' else '0 8000 She.\n'
    for a, h, q in (('train', 'dr1', 'fabc0'), ('train', 'dr2', 'mdef0'), ('test', 'dr1', 'mghi0')):
        for f in ('sa1', 'sx10', 'sx9'):
            pon(f'tim1/{a}/{h}/{q}/{f}.wav', wav(8000))
            for x in ('phn', 'wrd', 'txt'):
                if (q, f, x) != ('mdef0', 'sx9', 'wrd'): pon(f'tim1/{a}/{h}/{q}/{f}.{x}', r(x))
    pon('tim1/doc/spkrinfo.txt', """; cabecera\nABC0  F  1  TRN  03/03/86  06/17/60  5'4"   WHT  BS\nDEF0  M  2  TRN  02/03/86  07/18/51  5'11"  WHT  MS  one  two   words\nGHI0  M  1  TST  01/29/86  12/02/62  6'0"   ???  HS  x\n""")
    pon('tim2/train/x.txt', 'x'); pon('tim2/test/x.txt', 'x'); pon('tim2/doc/x.txt', 'x'); pon('tim3/train/x.txt', 'x'); pon('tim4/train/x.txt', 'x'); pon('tim4/test/x.txt', 'x'); pon('tim4/doc/spkrinfo.txt', 'a b\nc d\n')
    for f in ('s1', 's2.b', 's3'): pon(f'cor/{f}.wav', wav(80))
    pon('cor/s1.TextGrid', 'x'); pon('cor/otra/s3.TextGrid', 'x')
    # otros formatos: IDX, CMU, HTK, BDF/EDF, Carstens y xlsx
    S = struct.pack
    pon('i1.idx', b'\0\0\x08\x01' + S('>i', 6) + bytes(range(250, 256))); pon('i2.idx', b'\0\0\x09\x02' + S('>2i', 2, 3) + bytes(range(125, 131)))
    for j, (t, k) in enumerate(((0x0b, 'h'), (0x0c, 'i'), (0x0d, 'f'), (0x0e, 'd'))): pon(f'i{j + 3}.idx', bytes((0, 0, t, 3)) + S('>3i', 2, 2, 3) + S(f'>12{k}', *[x * 7 - 40 for x in range(12)]))
    pon('i7.idx', b'\0\0\x08\x01' + S('>i', 7) + bytes(6))
    cmu = lambda ch, fs, n, m: S('<4hi', 6, 0, ch, fs, n) + S(f'<{m}h', *[(x * 997) % 60000 - 30000 for x in range(m)])
    pon('q1.adc', cmu(1, 62, 40, 40)); pon('q2.adc', cmu(2, 62, 40, 40)); pon('q3.adc', cmu(1, 0, 40, 40)); pon('q4.adc', cmu(1, 62, 0, 40)); pon('q5.adc', cmu(1, 62, 40, 30))
    htk = lambda n, k: S('>2i2h', n, 10000, 8 * k, 9) + S(f'>{2 * n * k}f', *[0.3 + 0.41 * (x % (2 * k)) + x / 900 for x in range(2 * n * k)])
    pon('v1.fb', htk(5, 4)); pon('v2.fb', htk(1, 1)); pon('v3.fbx', htk(5, 4)); pon('v4.fb', htk(5, 4) + b'x')
    c = lambda t, n: str(t).encode().ljust(n)[:n]
    def bdf(nombres, marcos, k, ancho, valores, dur='1', cab=None, ks=None):
        n = len(nombres); h = (b'\xffBIOSEMI' if ancho == 3 else c('0', 8)) + c('sujeto', 80) + c('registro', 80) + c('01.02.24', 8) + c('10.11.12', 8) + c(cab or (n + 1) * 256, 8) + c('24BIT' if ancho == 3 else 'EDF+C', 44) + c(marcos, 8) + c(dur, 8) + c(n, 4)
        h += b''.join(c(x, 16) for x in nombres) + c('', 80 * n) + b''.join(c('uV', 8) for _ in nombres)
        for x in (-262144, 262143, -8388608, 8388607): h += b''.join(c(x, 8) for _ in nombres)
        h += c('', 80 * n) + b''.join(c(x, 8) for x in (ks or [k] * n)) + c('', 32 * n)
        return h + b''.join((v & (256 ** ancho - 1)).to_bytes(ancho, 'little') for m in range(marcos) for i in range(n) for v in valores(m, i, k, n))
    onda_ = lambda m, i, k, n: [((m * k + j) * (i + 3) * 131) % 5000 - 2500 for j in range(k)] if i < n - 1 else [(0, 1, 1, 3, 2, 0, 128, 130)[(m * k + j) // 5 % 8] * (1 if n < 30 else 257) for j in range(k)]
    pon('e1.bdf', bdf([f'A{i}' for i in range(1, 18)] + [f'EXG{i}' for i in range(1, 8)] + ['Status'], 3, 64, 3, onda_)); pon('e2.bdf', bdf([f'A{i}' for i in range(1, 41)] + ['Status'], 2, 32, 3, onda_)); pon('e3.bdf', bdf([f'A{i}' for i in range(1, 74)], 2, 16, 3, onda_))
    def notas(txt): return lambda m, i, k, n: onda_(m, i, k, n + 1) if i < n - 1 else [int.from_bytes(txt[m].encode().ljust(2 * k, b'\0')[2 * j:2 * j + 2], 'little') for j in range(k)]
    pon('e4.edf', bdf(['Fp1', 'Fp2', 'EDF Annotations'], 3, 32, 2, notas(['+0\x14\x14\0+0.5\x14hola\x14\0', '+1\x14\x14\0+1.25\x14Trigger-7\x14\0', '+2\x14\x14\0+1.25\x14Trigger-8\x14\0'])))
    pon('e5.edf', bdf(['Fp1', 'EDF Annotations'], 2, 32, 2, notas(['+0\x14\x14\0+0.5\x14hola\x14\0', '+0.5\x14otra\x14\0']))); pon('e6.edf', bdf(['Fp1', 'EDF Annotations'], 1, 32, 2, notas(['hola\x14\0'])))
    pon('e7.bdf', bdf(['a', 'b'], 1, 32, 3, onda_, cab=512)); pon('e8.bdf', bdf(['a', 'b'], 1, 32, 3, onda_, ks=[32, 16])); pon('e9.edf', bdf(['a', 'b', 'c'], 4, 25, 2, onda_, dur='0.5'))
    def ag(extra, k, m, tam=512):
        h = f'AG50xDATA_V003\n{tam:08d}\nNumberOfChannels=3\nSamplingFrequencyHz=250\n{extra}'.encode(); return h.ljust(tam - 1, b'\n') + b'\0' + S(f'<{3 * k * m}f', *[x * 0.37 - 20 for x in range(3 * k * m)])
    pon('g1.pos', ag('', 7, 6)); pon('g2.pos', ag('', 7, 6) + b'xx'); pon('g3.pos', ag('', 7, 1).replace(b'V003', b'V009'))
    pon('g1.amp', ag(''.join(f'Calf_Channel_{i}=[ ' + ' '.join(f'{i + j / 7:.4f}' for j in range(9)) + ' ]\n' for i in range(3)), 9, 5, 700))
    import io, zipfile
    R = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'
    def xlsx(filas, comunes='', tipo='sheet', hoja=True, metodo=8):
        b = io.BytesIO(); z = zipfile.ZipFile(b, 'w', metodo)
        def mete(n, t): z.writestr(zipfile.ZipInfo(n, (2020, 1, 1, 0, 0, 0)), '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n' + t, metodo)
        mete('[Content_Types].xml', f'<Types xmlns="x"><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.{tipo}.main+xml"/></Types>')
        mete('xl/workbook.xml', '<workbook xmlns:r="r"><sheets><sheet name="Uno" sheetId="1" r:id="rId3"/><sheet name="Dos" sheetId="2" r:id="rId4"/></sheets></workbook>')
        mete('xl/_rels/workbook.xml.rels', f'<Relationships><Relationship Id="rId1" Type="{R}/sharedStrings" Target="sharedStrings.xml"/><Relationship Id="rId4" Type="{R}/worksheet" Target="worksheets/sheet2.xml"/><Relationship Id="rId3" Type="{R}/worksheet" Target="/xl/worksheets/sheet1.xml"/></Relationships>')
        if hoja: mete('xl/worksheets/sheet1.xml', f'<worksheet><cols><col min="1"/></cols><sheetData>{filas}</sheetData><pageMargins left="0.7"/></worksheet>')
        mete('xl/worksheets/sheet2.xml', '<worksheet><sheetData><row r="1"><c r="A1"><v>9</v></c></row></sheetData></worksheet>')
        mete('xl/sharedStrings.xml', f'<sst>{comunes}</sst>'); z.close(); return b.getvalue()
    def fila_(n, *v): return f'<row r="{n}">' + ''.join(f'<c r="{x[0]}{n}"' + (f' t="s"><v>{x[1:]}</v></c>' if x[1] in '0123456789' and x[0] in 'ABC' and n == 1 else '/>' if x[1:] == '-' else f'><v>{x[1:]}</v></c>') for x in v) + '</row>'
    si = '<si><t>nombre </t></si><si><r><t>dos</t></r><r><t xml:space="preserve"> partes</t></r><rPh sb="0" eb="1"><t>no</t></rPh></si><si><t>ñ &amp; &lt;x&gt; &#233;</t></si>'
    pon('w1.xlsx', xlsx(fila_(1, 'A0', 'B1', 'C2') + fila_(2, 'A1', 'B2.5', 'C-3') + fila_(3, 'A4', 'C6') + '<row r="4"/>' + fila_(5, 'B7') + fila_(6, 'A8', 'B-', 'C9'), si))
    pon('w2.xlsx', xlsx(fila_(1, 'A0', 'B1') + '<row r="2"><c r="A2" t="inlineStr"><is><t>texto</t></is></c><c r="B2" t="b"><v>1</v></c></row>', si, metodo=0)); pon('w3.xlsx', xlsx(fila_(1, 'A0') + fila_(2, 'A1', 'B2'), si)); pon('w4.xlsx', xlsx(fila_(1, 'A0', 'B1'), si)); pon('w5.xlsx', xlsx('', si))
    pon('w6.xlsx', xlsx('', si, hoja=False)); pon('w7.xlsx', b'PK\3\4 no es un zip de verdad'); pon('w8.xlsx', xlsx(fila_(1, 'B0', 'C1') + fila_(2, 'B1', 'C2'), si, tipo='template')); pon('w9.xlsx', xlsx(fila_(1, 'A0', 'B1') + fila_(2, 'A1', 'B2') + '<row r="3"><c r="A3" s="1"/><c r="B3" s="1"/></row>', si))
    pon('peli.wav', wav(1600)); pon('peli1.png', b'x'); pon('peli10.png', b'x'); pon('peli2.png', b'x'); pon('sinfotos.wav', wav(100)); pon('nosonido.wav', b'nada de nada')
    pon('cine.mov', b'a' * 600); pon('cine.AVI', b'a' * 512); pon('corto.avi', b'a' * 511)
    pon('kt1.txt', ''.join(' '.join(str((i * 37 + j * 11) % 700 if j % 2 else 0 if i == 1 else i * 10 + j) for j in range(1, 41)) + '\n' for i in range(4))); pon('kt2.txt', '1 2 3\n4 5 6\n')
    w = wav(400); x = struct.unpack('<400h', w[44:]); e = struct.pack('<800h', *[v for a in x for v in (a, -a // 3)])
    pon('es.wav', w[:4] + S('<I', 36 + 1600) + w[8:22] + S('<HIIHH', 2, 16000, 64000, 4, 16) + b'data' + S('<I', 1600) + e)
    pon('sset.txt', 'File type = "ooTextFile"\nObject class = "StringSet"\n\nsize = 2\nitem []:\n' + ''.join(f'    item [{i}]:\n        class = "SimpleString"\n        name = ""\n        string = "{x}"\n' for i, x in ((1, 'seis'), (2, 'siete'))))
