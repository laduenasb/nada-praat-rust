"""Audit local files only. Hashes also detect copies across folders."""
import hashlib, json, subprocess
from pathlib import Path
root = Path(__file__).resolve().parents[2]
p = root/'Laboratorio/Nada-ragas'
out = {}
for v in json.loads((p/'catalogo.json').read_text(encoding='utf-8-sig'))['videos']:
    f = root/'Videos de ragas'/v['archivo']
    assert f.stat().st_size == v['bytes'] and int(f.stat().st_mtime)==v['modificado']
    info = json.loads(subprocess.check_output(['ffprobe','-v','error','-show_entries',
        'stream=codec_type,codec_name,duration,width,height:format=duration','-of','json',f]))
    with f.open('rb') as file:
        info['sha256'] = hashlib.file_digest(file,'sha256').hexdigest()
    out[v['archivo']]=info
(p/'streams.json').write_text(json.dumps(out,indent=2),encoding='utf8')
print(len(out),len(set(v['sha256'] for v in out.values())))
