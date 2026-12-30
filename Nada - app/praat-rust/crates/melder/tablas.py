"""Genera src/tablas.rs con las tablas de caracteres de Praat (kar/ y melder_textencoding.cpp). Tablas inesperadas = error."""
import pathlib, re
p = pathlib.Path(__file__).resolve().parent
src = p.parents[3] / 'Laboratorio/praat-fuente'
kar = (src / 'melder/melder_kar.h').read_text(encoding='utf8')
bits = {m[1]: m[2] for m in re.finditer(r'(mUCD_\w+) = ([^,\n]+)', kar)}
def bit(name):
    return eval(re.sub(r'mUCD_\w+', lambda m: str(bit(m[0])), bits[name]))
sep = bit('mUCD_SEPARATOR')
chars = []
for m in re.finditer(r'(?m)^\t\{ ([^,]+), 0x([0-9A-F]+),', (src / 'kar/UCD_features_generated.h').read_text(encoding='utf8')):
    flags = 0
    for f in m[1].split('|'):
        f = f.strip(); flags |= bit(f) if f in bits else 0 * len(re.fullmatch(r'0|kUCD_\w+', f)[0])
    if flags & sep: chars.append(int(m[2], 16))
assert {9, 10, 13, 32} <= set(chars) and len(chars) < 60, chars
names = dict(re.findall(r'#define (UNICODE_\w+)\s+(0x[0-9A-Fa-f]+)', (src / 'kar/UnicodeData.h').read_text(encoding='utf8', errors='replace')))
enc = (src / 'melder/melder_textencoding.cpp').read_text(encoding='utf8')
def table(name):
    body = re.sub(r'//.*|/\*.*?\*/', '', re.search(name + r' \[256\] = \{(.*?)\};', enc, re.S)[1])
    v = [int(names[x], 16) if x in names else int(x, 0) for x in re.findall(r'\w+', body)]
    assert len(v) == 256, (name, len(v)); return v
out = ['// SPDX-License-Identifier: GPL-3.0-or-later', '//! Generado por tablas.py desde kar/UCD_features_generated.h y melder/melder_textencoding.cpp. No editar.',
       f'pub const SEPARATORS: [u32; {len(chars)}] = {chars};']
for n, r in (('Melder_decodeWindowsLatin1', 'WINDOWS_LATIN1'), ('Melder_decodeMacRoman', 'MACROMAN')):
    out.append(f'pub const {r}: [u32; 256] = {table(n)};')
(p / 'src/tablas.rs').write_text('\n'.join(out) + '\n', encoding='utf8')
print('separadores', [hex(c) for c in chars])
