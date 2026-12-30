# SPDX-License-Identifier: GPL-3.0-or-later
# Genera src/ancestros.rs: ver un objeto como una de sus clases madre (lo que en C++ es una conversión implícita).
import re, pathlib
aqui = pathlib.Path(__file__).resolve().parent.parent
obj = aqui.parent / "objetos" / "src"
base = {}
for f in obj.glob("*.rs"):
    for m in re.finditer(r"pub struct (\w+)(?:<\w+>)? \{\s*pub base: ([\w:]+)", f.read_text(encoding="utf-8")): base[m[1]] = (m[2], f.stem)
def desciende(c, a):
    while c != a:
        if c not in base: return False
        c = base[c][0].split("::")[-1]
    return True
s = ["// SPDX-License-Identifier: GPL-3.0-or-later", "//! Generado por pruebas/ancestros.py a partir de praat-objetos. No editar.", "#![allow(non_snake_case)]", "use praat_objetos::{clases::*, thing::Data};"]
for a in "Function Sampled SampledXY Matrix Vector Sound RealTier Table TableOfReal Strings".split():
    d = [c for c in base if base[c][1] == "clases" and desciende(c, a)]
    for m, r, f in (("", "&", "downcast_ref"), ("_mut", "&mut ", "downcast_mut")):
        if m and a != "Matrix": continue
        s.append(f"pub fn como_{a}{m}(x: {r}dyn Data) -> Option<{r}{a}> {{")
        s.append(f"    let x = x.as_any{m}();")
        for c in d: s.append(f"    if x.is::<{c}>() {{ let y: {r}{a} = x.{f}::<{c}>()?; return Some(y); }}")
        s.append("    None\n}")
(aqui / "src/ancestros.rs").write_text("\n".join(s) + "\n", encoding="utf-8", newline="\n")
print({a: 0 for a in ()}, len(base))
