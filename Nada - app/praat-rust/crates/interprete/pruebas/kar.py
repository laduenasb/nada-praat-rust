# SPDX-License-Identifier: GPL-3.0-or-later
# Genera src/kar.rs (clases de caracteres) a partir de kar/UCD_features_generated.h.
import re, os
aqui = os.path.dirname(os.path.abspath(__file__))
fuente = os.path.join(aqui, '..', '..', '..', '..', '..', 'Laboratorio', 'praat-fuente', 'kar', 'UCD_features_generated.h')
G = [('SPACE', ['BREAKING_SPACE', 'NON_BREAKING_SPACE']), ('NEWLINE', ['LINE_SEPARATOR', 'PARAGRAPH_SEPARATOR']), ('NULL', ['NULL']),
     ('UPPER', ['UPPERCASE_LETTER']), ('LETTER', ['UPPERCASE_LETTER', 'LOWERCASE_LETTER', 'TITLECASE_LETTER', 'MODIFIER_LETTER', 'OTHER_LETTER']),
     ('NUMBER', ['DECIMAL_NUMBER', 'LETTER_NUMBER', 'OTHER_NUMBER']), ('WORD', ['WORD_CHARACTER'])]
r = []; k = 0
for l in open(fuente, encoding='utf8'):
    m = re.match(r'\s*\{\s*(.*?),', l)
    if not m: continue
    f = set(x.strip().replace('mUCD_', '') for x in m[1].split('|'))
    v = sum(1 << i for i, (n, s) in enumerate(G) if f & set(s))
    if not r or r[-1][1] != v: r.append((k, v))
    k += 1
s = ['// SPDX-License-Identifier: GPL-3.0-or-later', '//! melder/melder_kar.h y kar/UCD_features_generated.h (Paul Boersma): clases de caracteres. Tabla generada por pruebas/kar.py.', '#![allow(non_snake_case)]']
s += [f'const {n}: u8 = {1 << i};' for i, (n, _) in enumerate(G)]
s += [f'const TOTAL: u32 = {k};', '/// Principio de cada tramo y sus clases.', f'static TRAMOS: [(u32, u8); {len(r)}] = [']
s += ['    ' + ', '.join('(%d, %d)' % x for x in r[i:i + 14]) + ',' for i in range(0, len(r), 14)] + ['];']
s.append('''fn clases(kar: char) -> u8 {
    let k = kar as u32;
    if k >= TOTAL { return 0; }
    if k < 128 { return ASCII[k as usize]; }
    TRAMOS[TRAMOS.partition_point(|x| x.0 <= k) - 1].1
}
static ASCII: [u8; 128] = {
    let (mut t, mut i, mut j) = ([0u8; 128], 0, 0);
    while i < 128 {
        while TRAMOS[j + 1].0 <= i as u32 { j += 1; }
        t[i] = TRAMOS[j].1;
        i += 1;
    }
    t
};
pub fn Melder_isHorizontalSpace(k: char) -> bool { clases(k) & SPACE != 0 }
pub fn Melder_isHorizontalOrVerticalSpace(k: char) -> bool { clases(k) & (SPACE | NEWLINE) != 0 }
pub fn Melder_isEndOfInk(k: char) -> bool { clases(k) & (SPACE | NEWLINE | NULL) != 0 }
pub fn Melder_isEndOfLine(k: char) -> bool { clases(k) & (NEWLINE | NULL) != 0 }
pub fn Melder_staysWithinInk(k: char) -> bool { (k as u32) < TOTAL && !Melder_isEndOfInk(k) }
pub fn Melder_staysWithinLine(k: char) -> bool { (k as u32) < TOTAL && !Melder_isEndOfLine(k) }
pub fn Melder_isLetter(k: char) -> bool { clases(k) & LETTER != 0 }
pub fn Melder_isUpperCaseLetter(k: char) -> bool { clases(k) & UPPER != 0 }
pub fn Melder_isAlphanumeric(k: char) -> bool { clases(k) & (LETTER | NUMBER) != 0 }
pub fn Melder_isWordCharacter(k: char) -> bool { clases(k) & WORD != 0 }
''')
open(os.path.join(aqui, '..', 'src', 'kar.rs'), 'w', encoding='utf8', newline='\n').write('\n'.join(s))
print(k, len(r))
