# kar/longchar.cpp (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.
from pathlib import Path
import re,ast
kar=Path.cwd().parents[3]/'Laboratorio/praat-fuente/kar'
codes=dict(re.findall(r'#define (UNICODE_\w+)\s+(0x\w+)',(kar/'UnicodeData.h').read_text('utf8')))
out=['// kar/longchar.cpp (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.',
'#[rustfmt::skip]','pub(super) static DATA:&[Info]=&[']
for line in (kar/'longchar.cpp').read_text('utf8').splitlines():
 if not line.startswith('{') or 'UNICODE_' not in line:continue
 a,b,al,d,ps,values,tail=re.match(r"""\{\s*('(?:\\.|.)'),\s*('(?:\\.|.)'),\s*(\d),\s*(\d),\s*\{\s*"([^"]*)",([^}]+)\},(.*)""",line).groups()
 u=codes[re.search('UNICODE_\\w+',tail)[0]]
 w=','.join(re.findall(r'\d+',values))
 assert len(w.split(','))==10,line
 enc=[ord(n) if isinstance(n,str) else n for n in ast.literal_eval(tail.split('UNICODE_')[0])]
 out.append(f'Info{{pair:[{ord(ast.literal_eval(a))},{ord(ast.literal_eval(b))}],u:{u},alphabet:{al},w:[{w}],ps:"{ps}",win:{enc[1]},code:{enc[3]}}},')
print(len(out)-3)
Path('src/tabla.rs').write_text('\n'.join(out+ ['];\n']),'utf8',newline='\n')
lines=(kar/'ipaSerifRegularPS.cpp').read_text('utf8').splitlines()
Path('src/ipa.ps').write_bytes(('% kar/ipaSerifRegularPS.cpp Copyright (C) 2005 Rafael Laboissiere GPL-2.0-or-later\n'+''.join(ast.literal_eval(l.rstrip(',')) for l in lines if l.startswith('"'))).encode('latin1'))

