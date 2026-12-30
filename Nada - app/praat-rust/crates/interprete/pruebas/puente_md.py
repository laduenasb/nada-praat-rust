# Genera PUENTE.md a partir de src/puente.rs.
import re, pathlib
raiz = pathlib.Path(__file__).parent.parent
t = (raiz / 'src/puente.rs').read_text(encoding='utf8')
out = ['# Puente hacia praat-numeros', '',
 'Generado con `python pruebas/puente_md.py` a partir de src/puente.rs. `VEC = Vec<f64>`, `MAT = praat_melder::tensor::Mat<f64>`, `STRVEC = Vec<String>`.',
 'El puente devuelve siempre `R<T>`; en praat-numeros la función puede devolver `T` sin más si en Praat no lanza errores.', '', '```rust']
for l in t.split('\n'):
    if l.startswith('//') and not l.startswith('//!') and 'SPDX' not in l: out.append('\n' + l)
    elif l.strip().startswith('///'): out.append(l.strip())
    elif m := re.match(r'\s+fn (.*);$', l): out.append('fn ' + m[1])
    elif m := re.match(r'pub fn (.*?) \{', l): out.append('fn ' + m[1])
    elif m := re.match(r'\s+(\w+)\((.*?)\) = ', l): out.append(f"fn {m[1]}({', '.join(a + ': f64' for a in m[2].split(', '))}) -> f64")
(raiz / 'PUENTE.md').write_text('\n'.join(out) + '\n```\n', encoding='utf8')
