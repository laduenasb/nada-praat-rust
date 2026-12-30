"""Collect study metadata from public AUTRIM articles. Never request embedded media."""
import html, sys
import json
import re
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

root = Path(__file__).resolve().parents[2]
catalog = json.loads((root / 'Nada - app/ui/ragas.json').read_text(encoding='utf-8-sig'))
directory = root / 'Laboratorio/Nada-ragas'
output = directory / 'fuentes.json'
if '--salida' in sys.argv:
    output = Path(sys.argv[sys.argv.index('--salida') + 1])
prior = json.loads(output.read_text(encoding='utf-8')) if output.exists() else {}


NUM = r'\d{1,4}(?:\.\d+)?'
SPAN = NUM + r'(?:\s*[–-]\s*' + NUM + r')?'
SPANS = re.compile(r'^(' + SPAN + r'(?:\s*[&,]\s*' + SPAN + r')*)(?:\s*[:.–-]\s*|\s+(?=[A-Z]))(.*)')


def number(text):
    value = float(text)
    return int(value) if value.is_integer() else value


def cues(line):
    """'54-61 & 65-67: Re' -> ([(54, 61), (65, 67)], 'Re'). Source errors are kept as written."""
    m = SPANS.match(line)
    if not m:
        return [], ''
    pairs = []
    for span in re.split(r'\s*[&,]\s*', m[1]):
        ends = re.findall(NUM, span)
        pairs.append((number(ends[0]), number(ends[-1])))
    return pairs, m[2]


def collect(slug):
    if '--refresh' not in sys.argv and prior.get(slug, {}).get('videos'):
        return prior[slug]
    url = 'https://autrimncpa.wordpress.com/' + slug + '/'
    response = subprocess.run(['curl.exe', '-fsSL', '--retry', '2', '--max-time', '25', url],
                              capture_output=True)
    data = response.stdout.decode('utf-8', 'replace').partition('class="entrytext">')[2]
    if not data:
        return {'url': url, 'error': response.stderr.decode(errors='replace') or 'entrytext'}
    data = data.split('class="sharedaddy')[0]
    data = re.sub(r'<iframe[^>]*player\.vimeo\.com/video/(\d+)[^>]*>',r'\nVIMEO \1\n',data)
    data = re.sub(r'<(?:br\b[^>]*|/p|/h\d|/div)>','\n',data)
    lines = [' '.join(x.split()) for x in html.unescape(re.sub('<[^>]+>', '', data)).splitlines()]
    videos = []
    info = {'url':url, 'videos':videos}
    section = {}
    for line in lines:
        if not line:
            continue
        line = line.replace('Perfromance by','Performance by').replace('Recorded by','Performance by')
        if not videos and not section:
            concepts = re.findall(r'\b(?:oscillat\w+|glid\w+|resting|omit\w*|avoid\w*|emphasi\w*|grace|variet\w*|version\w*|variant\w*|school\w*)\b',line,re.I)
            if concepts:
                info['conceptos'] = sorted(set(info.get('conceptos',[])) | set(t.lower() for t in concepts))
        field = re.match(r'^(Performance\s+by|Composition|Tal|Tala|Tone material|Time)\s*:?\s+(.+)', line, re.I)
        pairs, note = cues(line)
        if line.startswith('VIMEO '):
            videos.append(dict(section, vimeo=line.split()[1]))
            section = {}
        elif field:
            k, v = field[1].lower(), field[2].strip()
            if k in ('tone material','time'):
                info[k] = v[:75]
            elif len(v)<85:
                section[k] = v
        elif pairs:
            terms = re.findall(r'\b(?:andol[a-z]*|oscillation[s]?|glide[s]?|meend|sustained|held|resting|sam|mukhda|refrain|composition|antara|sthayi|tanpura|alap|taan[s]?|tans?|sargam|tihai|cadence)\b', note, re.I)
            for start, end in pairs:
                section.setdefault('times', []).append([start, end, sorted(set(x.lower() for x in terms))])
        elif re.search(r'\b(variet\w+|version\w*|variant\w*|school\w*|differ\w*|alternat\w*)\b',line,re.I) and not videos and not section:
            info['revisar_variantes'] = True
    if slug=='miyan-ki-malhar' and len(videos)==3:
        videos[2].update({'performance by':videos[1]['performance by'],'composition':'dhamar','tal':'Dhamar','parte':'bandish'})
        videos[1]['parte']='alap'
        videos[1].pop('tal',None)
        videos[1].pop('composition',None)
    return info


slugs = sorted({x['u'] for x in catalog}|{'kambhoji'})
with ThreadPoolExecutor(4) as pool:
    results = dict(zip(slugs,pool.map(collect,slugs)))
output.write_text(json.dumps(results,ensure_ascii=False,indent=2),encoding='utf-8')
print(len(results),sum(len(v.get('videos',[])) for v in results.values()))
print([k for k,v in results.items() if not v.get('videos')])

