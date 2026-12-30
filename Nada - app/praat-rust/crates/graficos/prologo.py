# sys/Graphics_image.cpp (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.
from pathlib import Path
import re,ast,json
cpp=(Path.cwd().parents[3]/'Laboratorio/praat-fuente/sys/Graphics_image.cpp').read_text('utf8')
body=cpp[cpp.index('if (interpolateX <= 1'):cpp.index('for (integer iy = iy1; iy <= iy2; iy ++) for (integer ix',cpp.index('if (interpolateX <= 1'))]
body=re.sub(r'/\*.*?\*/','',body,flags=re.S)
def cmd(m):
    s=m[1]
    fmt=''.join(ast.literal_eval(x) for x in re.findall(r'"[^"]*"',s))
    args=re.findall(r'Melder8_integer \(([^)]+)\)',s)
    assert fmt.count('%s')==len(args)
    return 'ps.push_str('+json.dumps(fmt)+');' if not args else 'write!(ps,'+json.dumps(fmt.replace('{','{{').replace('}','}}').replace('%s','{}'))+','+','.join(args)+').unwrap();'
body=re.sub(r'my d_printf \(my d_file,(.*?)\);',cmd,body,flags=re.S)
body=re.sub(r'if \((.*?)\) \{',r'if \1 {',body).replace('integer nx_new','let nx_new').replace('integer ny_new','let ny_new')
Path('src/image_ps.rs').write_text('// sys/Graphics_image.cpp (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.\nuse std::fmt::Write;\npub(crate) fn prolog(ps:&mut String,nx:i64,ny:i64,interpolateX:i64,interpolateY:i64){\n'+body+'}\n','utf8',newline='\n')

