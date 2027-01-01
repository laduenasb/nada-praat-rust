"""Genera src/clases.rs y src/enums.rs a partir de los *_def.h y *_enums.h de Praat, y PENDIENTE.md.

Hace lo mismo que el preprocesador de C: recorre cada _def.h una vez por método (declarar, copiar, comparar, leer y
escribir en texto y en binario) y traduce cada macro oo_. Una macro, una condición o un fragmento de C++ que no conoce
es un error; nada se salta en silencio.
"""
import collections, pathlib, re, sys
p = pathlib.Path(__file__).resolve().parent
src = p.parents[3] / 'Laboratorio/praat-fuente'
own = 'melder sys dwsys stat fon foned dwtools LPC EEG gram FFNet artsynth sensors main'.split()
files = {f.relative_to(src).as_posix(): f.read_text(encoding='utf8', errors='replace') for d in own for f in sorted((src / d).rglob('*')) if f.suffix in ('.h', '.cpp')}
strip = lambda s: re.sub(r'//[^\n]*', '', re.sub(r'/\*.*?\*/', '', s, flags=re.S))
squeeze = lambda s: re.sub(r'\s+', ' ', s).strip()
clean = {k: strip(v) for k, v in files.items() if k.endswith('_def.h')}

MODES = {  # nombre: (oo_X.h, condiciones activas)
    'declare': (None, {'DECLARING'}), 'copy': ('COPY', {'COPYING'}), 'equal': ('EQUAL', {'COMPARING'}),
    'encode': ('CAN_WRITE_AS_ENCODING', {'VALIDATING_ENCODING'}),
    'write_text': ('WRITE_TEXT', {'WRITING', 'WRITING_TEXT'}), 'read_text': ('READ_TEXT', {'READING', 'READING_TEXT'}),
    'describe': ('DESCRIPTION', {'DESCRIBING'}),
    'write_binary': ('WRITE_BINARY', {'WRITING', 'WRITING_BINARY'}), 'read_binary': ('READ_BINARY', {'READING', 'READING_BINARY'})}
FLAGS = set().union(*(v[1] for v in MODES.values())) | {'DESTROYING', 'DESCRIBING'}
CPP = {'copy': 'copy', 'equal': 'equal', 'encode': 'canWriteAsEncoding', 'write_text': 'writeText', 'read_text': 'readText', 'write_binary': 'writeBinary', 'read_binary': 'readBinary'}

def preprocess(text, active):
    """Quita las ramas #if inactivas. En «declarar», lo escrito a mano dentro de #if oo_DECLARING se devuelve aparte."""
    out, hand, stack = [], [], []
    for line in text.splitlines():
        d = re.match(r'\s*#\s*(\w+)\s*(.*)', line)
        if not d:
            if all(s[0] for s in stack):
                (hand if any(s[2] for s in stack) and not re.match(r'\s*oo_', line) else out).append(line)
        elif d[1] == 'if':
            e = d[2]
            assert not set(re.findall(r'oo_(\w+)', e)) - FLAGS, e
            py = re.sub(r'oo_(\w+)', lambda m: str(m[1] in active), e).replace('||', ' or ').replace('&&', ' and ').replace('!', ' not ')
            v = bool(eval(py)); stack.append([v, v, 'oo_DECLARING' in e and 'DECLARING' in active])
        elif d[1] == 'else':
            stack[-1][0] = not stack[-1][1]
        elif d[1] == 'endif':
            stack.pop()
        else:
            assert d[1] in ('define', 'undef') and d[2].startswith('ooSTRUCT'), line
    assert not stack
    return '\n'.join(out), '\n'.join(hand)

def balanced(s, i):
    depth = 0
    for j in range(i, len(s)):
        depth += (s[j] == '(') - (s[j] == ')')
        if depth == 0: return j
    raise ValueError(s[i:i + 80])

def tokens(s):
    """[(macro, [argumentos])] y ('C++', fragmento)."""
    i, out = 0, []
    while True:
        m = re.search(r'\boo_(\w+)', s[i:])
        raw = squeeze(s[i:i + m.start()] if m else s[i:])
        if raw: out.append(('C++', raw))
        if not m: return out
        i += m.end(); args = []
        k = re.match(r'\s*\(', s[i:])
        if k and m[1] not in ('ENDFROM', 'VERSION_ELSE', 'VERSION_END'):
            j = balanced(s, i + k.end() - 1)
            args = [squeeze(a) for a in s[i + k.end():j].split(',')]
            i = j + 1
        out.append((m[1], args))

# ---------- enumeraciones ----------
enums, rs = {}, []
for name, text in files.items():
    if not name.endswith('_enums.h'): continue
    for m in re.finditer(r'enums_begin \((\w+), *(-?\w+)\)(.*?)enums_end \(\1, *(-?\w+), *(\w+)\)', re.sub(r' +,', ',', strip(text)), re.S):
        items = [(a[1], int(a[2]), a[3], a[4]) for a in re.finditer(r'enums_(add|alt) \(\w+, *(?:(-?\d+), *)?(\w+), *U"((?:[^"\\]|\\.)*)"\)'.replace('(add|alt)', '(add)'), m[3])]
        alts = re.findall(r'enums_alt \(\w+, *(\w+), *U"((?:[^"\\]|\\.)*)"\)', m[3])
        items = [(w, v, t) for _, v, w, t in items]
        assert len(items) == m[3].count('enums_add') and len(alts) == m[3].count('enums_alt'), (name, m[1])
        val = {w: v for w, v, _ in items}
        val = {**val, 'MIN': int(m[2]) if m[2].lstrip('-').isdigit() else val[m[2]], 'MAX': int(m[4]) if m[4].lstrip('-').isdigit() else val[m[4]]}
        val['DEFAULT'] = int(m[5]) if m[5].isdigit() else val[m[5]]
        # Definidas una vez por sistema: la primera rama de melder_enums.h es la de Windows.
        assert m[1] not in enums or enums[m[1]] == val or m[1] in ('kMelder_inputSoundSystem', 'kMelder_outputSoundSystem'), m[1]
        if m[1] in enums: continue
        enums[m[1]] = val
        word = lambda w: 'NONE_' if w == '_' else w   # `_` no puede ser un nombre en Rust
        body = [f'    pub const {word(w)}: Self = Self({v});' for w, v in {'UNDEFINED': -1, **val}.items()]
        texts = ''.join(f'{v} => "{t}", ' for v, t in {v: t for _, v, t in reversed(items)}.items())
        order = [(a[1], a[2]) for a in re.finditer(r'enums_(?:add \(\w+, *-?\d+,|alt \(\w+,) *(\w+), *U"((?:[^"\\]|\\.)*)"\)', m[3])]
        tests = ''.join(f'if same(s, "{t}") {{ return Self::{word(w)}; }} ' for w, t in order)
        rs += [f'/// {name}', '#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]', f'pub struct {m[1]}(pub i32);', f'impl {m[1]} {{', *body,
               f'    pub fn text(self) -> &\'static str {{ match self.0 {{ {texts}_ => Self::DEFAULT.text() }} }}',
               f'    pub fn value(s: &str) -> Self {{ {tests}match s {{ "\\t" => Self::DEFAULT, "\\n" => Self::MAX, _ => Self::UNDEFINED }} }}', '}']
(p / 'src/enums.rs').write_text('\n'.join(['// SPDX-License-Identifier: GPL-3.0-or-later', '//! Generado por genera.py desde los *_enums.h de Praat. No editar.',
    '#![allow(non_camel_case_types, non_upper_case_globals, clippy::all)]', 'use praat_melder::abcio::equal_first_insensitive as same;', *rs]) + '\n', encoding='utf8')

# ---------- clases ----------
defs, order, unused = {}, [], []   # nombre: dict(kind, parent, file, tokens por modo)
included = collections.defaultdict(set)
for name, text in files.items():
    if not name.endswith('.cpp'): continue
    mode = None
    for inc in re.findall(r'(?m)^\s*#\s*include "([^"]+)"', text):
        inc = inc.split('/')[-1]
        if re.match(r'oo_\w+\.h', inc): mode = inc[3:-2]
        elif inc.endswith('_def.h') and mode: included[inc].add(mode)
headers = {i.split('/')[-1] for t in files.values() for i in re.findall(r'(?m)^\s*#\s*include "([^"]+_def\.h)"', t)}
for name, text in clean.items():
    short = name.split('/')[-1]
    if short not in headers: unused.append(name); continue
    per = {m: preprocess(text, v[1]) for m, v in MODES.items()}
    for mode, (code, hand) in per.items():
        current = None
        for t, a in tokens(code):
            if t in ('DEFINE_CLASS', 'DEFINE_STRUCT'):
                current = a[0]
                d = defs.setdefault(current, dict(kind=t[7:], parent=a[1] if t == 'DEFINE_CLASS' else None, file=name, short=short, code={}))
                if mode == 'declare': order.append(current)
                assert d['file'] == name; d['code'][mode] = []
            elif t in ('END_CLASS', 'END_STRUCT'):
                assert a[0] == current, (name, a, current); current = None
            elif current is None:
                assert t == 'C++' and re.fullmatch(r'(typedef [^;]*;|struct \w+;|class \w+;|#.*| )*', a), (name, t, a)
            else: defs[current]['code'][mode].append((t, a))

implement = {}
for name, text in files.items():
    if name.endswith('.cpp'):
        for m in re.finditer(r'(?m)^\s*(?:Thing_implement|_Collection_implement) \((\w+), *(?:\w+Of, *\w+, *)?(\w+), *(\d+)\)', strip(text)):
            if m[1] != 'klas': implement[m[1]] = (m[2], int(m[3]))
manual = {(m[1], m[2]) for n, t in files.items() if n.endswith('.cpp') for m in re.finditer(r'(?m)^(?:void|bool) struct(\w+) :: v1?_(copy|equal|canWriteAsEncoding|writeText|readText|writeBinary|readBinary|repair) \(', t)}
manual |= {(m[1], m[2]) for n, t in files.items() for m in re.finditer(r'void struct(\w+) :: v1_(writeText) \(MelderFile file\);', t) if False}
collections_ = {'Collection': 'CollectionOf', 'Ordered': 'OrderedOf', 'Sorted': 'SortedOf', 'SortedSet': 'SortedSetOf', 'SortedSetOfString': 'SortedSetOfStringOf'}
subclasses, foreign, items_of = {}, {}, {}
for name, text in files.items():
    if not name.endswith('.h') or name.endswith('_def.h'): continue
    text = strip(text)
    for m in re.finditer(r'(?m)^\s*(Thing_define|Collection_define) \((\w+), *(\w+)(?:, *(\w+))?\) \{', text):
        depth, i = 0, m.end() - 1
        while True:
            depth += (text[i] == '{') - (text[i] == '}')
            if depth == 0: break
            i += 1
        body, prev = text[m.end():i], None
        while body != prev: prev, body = body, re.sub(r'\{[^{}]*\}|\([^()]*\)|(?m:^\s*#.*$)', ' FN ', body)
        members = [squeeze(x) for x in body.split(';') if x.strip() and 'FN' not in x and not re.match(r'\s*(public:\s*)?(typedef|using|friend|static)\b|\s*public:\s*$', x)]
        if m[1] == 'Collection_define': collections_[m[2]] = m[3]; items_of[m[2]] = m[4]
        else: subclasses[m[2]] = m[3]
        if members: foreign[m[2]] = members
parent = {**{k: v['parent'] for k, v in defs.items() if v['kind'] == 'CLASS'}, **subclasses}
def descends(c, a):
    while c and c != a: c = parent.get(c)
    return c == a
BASE = {'CollectionOf': 'Collection', 'OrderedOf': 'Ordered', 'SortedOf': 'Sorted', 'SortedSetOf': 'SortedSet', 'SortedSetOfStringOf': 'SortedSetOfString'}
for c, t in collections_.items():
    if c not in BASE.values(): parent[c] = BASE[t]
for c in subclasses:   # subclases de una colección: Categories
    if parent.get(c) in collections_: collections_[c] = collections_[parent[c]]
for c, q in (('Ordered', 'Collection'), ('Sorted', 'Collection'), ('SortedSet', 'Sorted'), ('SortedSetOfString', 'SortedSet'), ('Collection', 'Daata')): parent[c] = q

# Clases con datos propios fuera de su _def.h, o que cuelgan de una de ellas: se traducen con su módulo.
data = [c for c in parent if descends(c, 'Daata') and c != 'Daata']
for c, why in (('AnyTier', 'puntos vistos como SortedSetOfDoubleOf <AnyPoint>: cada clase hija declara los suyos'), ('CPP', '')): foreign.pop(c)
EXTRA = {'FormantPath': [('dummyPath', 'Vec<i64>', 'Default::default()')], 'CPP': [('voiced', 'Vec<bool>', 'Default::default()')]}   # fuera de su _def.h: Praat no lo copia ni lo guarda
blocked = {c for c in data if any(descends(c, f) for f in foreign)}
used = {a[i] for d in defs.values() for c in d['code'].values() for t, a in c for i in ([0, 2] if t.startswith('COLLECTION') else [0] if t == 'OBJECT' else [])}
data = [c for c in data if c not in blocked and c not in BASE.values()]
def key(c):   # los padres antes que los hijos
    n = 0
    while c != 'Daata': c = parent[c]; n += 1
    return n
data.sort(key=lambda c: (key(c), c))

# ---------- fragmentos de C++ escritos a mano en los _def.h ----------
RAW = {
    'integer max; max = texgetinteger (_textSource_); numberOfRoots = max - numberOfRoots + 1;': 'let max = t.i32()?; self.numberOfRoots = max - self.numberOfRoots + 1;',
    'integer max; max = bingetinteger32BE (_filePointer_); numberOfRoots = max - numberOfRoots + 1;': 'let max = f.i32()?; self.numberOfRoots = max - self.numberOfRoots + 1;',
    'onlyReals = true;': 'self.onlyReals = true;',
    'if (! onlyReals) {': 'if !self.onlyReals {', '}': '}',
    'eigen = Thing_new (Eigen);': 'self.eigen = Some(Box::default());',
    'eigen -> onlyReals = true;': 'self.eigen.as_mut().unwrap().onlyReals = true;',
    'our plasticity = 1.0;': 'self.plasticity = 1.0;',
    'stimuliAreSounds = true;': 'self.stimuliAreSounds = true;',
    'if (xmin > xmax) Melder_throw (U"Wrong xmin ", xmin, U" and xmax ", xmax, U".");':
        'if self.xmin > self.xmax { return throw(format!("Wrong xmin {} and xmax {}.", double(self.xmin), double(self.xmax))); }',
    'Melder_require (xmax >= xmin, U"xmax should be at least as great as xmin."); Melder_require (nx >= 1, U"nx should be at least 1."); Melder_require (dx > 0.0, U"dx should be positive.");':
        'require(self.xmax >= self.xmin, "xmax should be at least as great as xmin.")?; require(self.nx >= 1, "nx should be at least 1.")?; require(self.dx > 0.0, "dx should be positive.")?;',
    'if (ymin > ymax) { Melder_throw (U"ymax should be at least as great as ymin."); } if (ny < 1) { Melder_throw (U"ny should be at least 1."); } if (dy <= 0.0) { Melder_throw (U"dy should be positive."); }':
        'if self.ymin > self.ymax { return throw("ymax should be at least as great as ymin."); } if self.ny < 1 { return throw("ny should be at least 1."); } if self.dy <= 0.0 { return throw("dy should be positive."); }',
    'if (Melder_debug == 45) Melder_casual (U"structMatrix :: read:" U" Going to read ", our ny, U" rows" U" of ", our nx, U" columns.");': '',
    'for (integer i = 1; i <= our nx; i ++) our z [2] [i] = - our z [2] [i];': 'for x in self.z.row_mut(2) { *x = -*x; }',
    'if (our learningRate != 0.0) our weightLeak /= our learningRate; if (our dummyWeightUpdateRule == 1) { our instar = 1.0; our outstar = 0.0; } if (our dummyWeightUpdateRule == 2) { our instar = 0.0; our outstar = 1.0; } if (our dummyWeightUpdateRule == 3) { our instar = 0.5; our outstar = 0.5; }':
        'if self.learningRate != 0.0 { self.weightLeak /= self.learningRate; } if let Some((i, o)) = match self.dummyWeightUpdateRule { 1 => Some((1.0, 0.0)), 2 => Some((0.0, 1.0)), 3 => Some((0.5, 0.5)), _ => None } { self.instar = i; self.outstar = o; }',
    'our activityLeak = - our activityLeak;': 'self.activityLeak = -self.activityLeak;',
    'if (our numberOfRows < our numberOfColumns) { integer tmp = our numberOfRows; our numberOfRows = our numberOfColumns; our numberOfColumns = tmp; our isTransposed = true;':
        'if self.numberOfRows < self.numberOfColumns { std::mem::swap(&mut self.numberOfRows, &mut self.numberOfColumns); self.isTransposed = true;',
    '} else { our isTransposed = false;': '} else { self.isTransposed = false;',
    'our initialStateProbs = copy_VEC (our transitionProbs.row (1).part (1, our numberOfStates)); our transitionProbs = copy_MAT (our transitionProbs.horizontalBand (2, our numberOfStates + 1));':
        'manual::HMM_version0(self);',
    'numberOfInputs = numberOfUnitsInLayer [1]; numberOfOutputs = numberOfUnitsInLayer [numberOfLayers + 1]; for (integer ilayer = 1; ilayer <= numberOfLayers; ilayer ++) numberOfUnitsInLayer [ilayer] = numberOfUnitsInLayer [ilayer + 1]; numberOfUnitsInLayer. resize (numberOfLayers);':
        'self.numberOfInputs = self.numberOfUnitsInLayer[0]; self.numberOfOutputs = *self.numberOfUnitsInLayer.last().unwrap(); self.numberOfUnitsInLayer.remove(0);',
    'bookkeeping (this); FFNet_setNonLinearity (this, nonLinearityType); FFNet_setCostFunction (this, costFunctionType);': 'manual::FFNet_bookkeeping(self)?;',
    # Punteros a función: en Rust se eligen por nonLinearityType, costFunctionType y type.
    'thy nonLinearity = our nonLinearity; thy nlClosure = our nlClosure; thy costFunction = our costFunction; thy cfClosure = our cfClosure;': '',
    'DataModeler_setBasisFunctions (thee, thy type);': '', 'DataModeler_setBasisFunctions (this, type);': '',
    'xVariableName = Melder_dup (U""); yVariableName = Melder_dup (U"");': 'self.xVariableName = Some(String::new()); self.yVariableName = Some(String::new());',
    'DTW_Path_Query_init (& pathQuery, ny, nx); DTW_Path_recode (this);': 'manual::DTW_after_reading(self)?;',
    'OTGrammar_sort (this);': 'manual::OTGrammar_sort(self)?;', 'OTMulti_sort (this);': 'manual::OTMulti_sort(self)?;',
    'MelderFolder_copy (& Data_directoryBeingRead, & rootDirectory);': 'self.rootDirectory = directory_being_read();',
    'options = PhonationGridPlayOptions_create (); PhonationGrid_setNames (this);': 'self.options = Some(Box::default()); manual::PhonationGrid_setNames(self);',
    'options = VocalTractGridPlayOptions_create (); VocalTractGrid_setNames (this);': 'self.options = Some(Box::default()); manual::VocalTractGrid_setNames(self);',
    'options = CouplingGridPlayOptions_create (); glottis = PhonationTier_create (xmin, xmax); CouplingGrid_setNames (this);':
        'self.options = Some(Box::default()); manual::CouplingGrid_after_reading(self);',
    'options = FricationGridPlayOptions_create (); FricationGrid_setNames (this);': 'self.options = Some(Box::default()); manual::FricationGrid_setNames(self);',
    'options = KlattGridPlayOptions_create (); KlattGrid_setNames (this);': 'self.options = Some(Box::default()); manual::KlattGrid_setNames(self);',
    # El espectrograma antiguo se aparta mientras se escribe: se escribe como ausente.
    '{ autoImage save = dummySpectrogram.move();': 'let dummySpectrogram: Option<Box<Image>> = None;', 'dummySpectrogram = save.move(); }': '',
    '{ autoStrings strings = WordList_to_Strings (our wordList.get());': '{ let mut nativize = false;',
    'Strings_nativize (strings.get());': 'nativize = true;',
    'our wordList = Strings_to_WordList (strings.get()); }': 'manual::SpellingChecker_after_reading(self, nativize)?; }',
    'd_phonemeSetName = Melder_dup (d_languageName.get());': 'self.d_phonemeSetName = self.d_languageName.clone();',
    'path = FormantPath_to_TextGrid_version0 (this, dummyPath.get()); dummyPath. reset();': 'let indices = std::mem::take(&mut self.dummyPath); self.path = Some(Box::new(crate::formantpath::FormantPath_to_TextGrid_version0(self, &indices)?));',
    'SpeechSynthesizer_checkAndRepairLanguageAndVoiceNames (this);': 'note_pending("SpeechSynthesizer_checkAndRepairLanguageAndVoiceNames");',
}
raw_used = set()
untranslated = {}
EIGEN2 = 'manual::Eigen2_version0'
pend = []

SCALAR = {'BYTE': ('i8', 'i8', 'i8'), 'INT': ('i32', 'i16', 'i16'), 'INTEGER': ('i64', 'integer32', 'i32'), 'INTEGER16': ('i64', 'integer16', 'i16'), 'UBYTE': ('u8', 'u8', 'u8'),
          'INT16': ('i16', 'i16', 'i16'), 'INT32': ('i32', 'i32', 'i32'), 'FLOAT': ('f64', 'r32', 'r32'), 'DOUBLE': ('f64', 'r64', 'r64'), 'BOOLEAN': ('bool', 'eb', 'bool8'), 'QUESTION': ('bool', 'eq', 'bool8')}
VECTOR = {'VEC': 'DOUBLE', 'obsoleteVEC32': 'FLOAT', 'INTVEC': 'INTEGER', 'INTVEC16': 'INTEGER16', 'BOOLVEC': 'BOOLEAN', 'BYTEVEC': 'UBYTE', 'COMPVEC': 'COMPLEX'}
MATRIX = {'MAT': 'DOUBLE', 'obsoleteMAT32': 'FLOAT', 'INTMAT': 'INTEGER', 'COMPMAT': 'COMPLEX', 'BYTEMAT': 'UBYTE'}
STRINGS = {'STRING': 'w16', 'LSTRING': 'w32'}
fld = lambda x: f'r#{x}' if x in ('type', 'loop', 'match', 'ref', 'in', 'move', 'box') else x
rtype = lambda s: '(f64, f64)' if s == 'COMPLEX' else SCALAR[s][0]

def path(x):
    a = [y.strip() for y in x.split('->')]
    return 'self.' + ''.join(fld(y) + '.as_mut().unwrap().' for y in a[:-1]) + fld(a[-1])
def size(e, reading=False):
    if e.isdigit(): return e
    m = re.fullmatch(r'([\w >-]+?)( \+ 1)?', e)
    if e.endswith('.size'): return f'self.{e[:-5]}.at.len()'
    assert m and (m[1].isidentifier() or '->' in m[1]), e
    return f'dim({path(m[1])}){m[2] or ""}'

def scalar(mode, s, v, name):   # v: expresión del valor; name: lista de &str
    if s == 'COMPLEX': return {'write_text': f'f.complex({v}, {name});', 'read_text': 't.complex()?', 'write_binary': f'f.complex({v});', 'read_binary': 'f.complex()?'}[mode]
    ty, text, binary = SCALAR[s]
    if mode == 'write_text':
        if ty[0] in 'iu': return f'f.integer({v} as i64, {name});'
        return f'f.{text}({v}, {name});'
    if mode == 'read_text':
        if ty == 'f64': return 't.real()?'
        if ty == 'bool': return f't.{text}()?'
        return f't.{ {"INTEGER": "i32", "INTEGER16": "i32"}.get(s, binary) }()? as {ty}'
    if mode == 'write_binary':
        if s in ('INTEGER', 'INTEGER16'): return f'f.{text}({v})?;'
        if ty[0] in 'iu': return f'f.{ {"i8": "u8"}.get(binary, binary) }({v} as i64);'
        return f'f.{binary}({v});'
    return f'f.{binary}()?' + (f' as {ty}' if ty[0] in 'iu' else '')

fields, defaults = {}, {}
# ---------- oo_DESCRIPTION.h ----------
WA = {'BYTE': 'bytewa', 'INT16': 'int16wa', 'INT': 'intwa', 'INT32': 'intwa', 'INTEGER': 'integerwa', 'INTEGER16': 'integerwa', 'UBYTE': 'ubytewa', 'FLOAT': 'floatwa', 'DOUBLE': 'doublewa', 'COMPLEX': 'complexwa',
      'BOOLEAN': 'booleanwa', 'QUESTION': 'questionwa', 'STRING': 'stringwa', 'LSTRING': 'lstringwa'}
def described(c):
    """[(línea de la descripción, expresión de la dirección)]"""
    enumerado = lambda e: f'Some(Enumerado {{ texto: |i| {e}(i).text(), valor: |s| {e}::value(s).0 }})'
    clase = lambda k: f'Some(|| ({k}_class.create)().describe())' if k in data or k in BASE.values() or k == 'Daata' else 'None'
    r = []
    def pon(x, wa, dir=None, rank=0, tag='None', en='None', conj='None', max1=None, max2=None):
        q = lambda s: f'Some("{s}")' if s else 'None'
        r.append((f'Miembro {{ name: "{x}", tipo: {wa}, rank: {rank}, tag: {tag}, enumerado: {en}, conjunto: {conj}, max1: {q(max1)}, max2: {q(max2)} }},', dir or f'self.{fld(x)}.dir()'))
    if defs[c]['kind'] == 'CLASS': pon(c, 'inheritwa', 'Dir::Nada', tag=clase(defs[c]['parent']))
    for t, a in defs[c]['code'].get('describe', []):
        if t in ('FROM', 'ENDFROM') or t.startswith('TRANSIENT'): continue
        if t in WA: pon(a[0], WA[t])
        elif t in VECTOR: pon(a[0], WA[VECTOR[t]], rank=1, max1=a[1])
        elif t in MATRIX: pon(a[0], WA[MATRIX[t]], rank=2, max1=a[1], max2=a[2])
        elif t == 'STRING_VECTOR': pon(a[0], 'stringwa', rank=1, max1=a[1])
        elif t == 'DOUBLE_SET': pon(a[0], 'doublewa', rank=3, conj=enumerado(a[1]))
        elif t == 'ENUM': pon(a[1], 'enumwa', en=enumerado(a[0]))
        elif t == 'STRUCT': pon(a[1], 'structwa', tag=f'Some(|| Some(&{a[0]}_description))')
        elif t == 'STRUCTVEC': pon(a[1], 'structwa', rank=1, tag=f'Some(|| Some(&{a[0]}_description))', max1=a[2])
        elif t == 'STRUCT_SET': pon(a[1], 'structwa', rank=3, tag=f'Some(|| Some(&{a[0]}_description))', conj=enumerado(a[2]))
        elif t == 'OBJECT': pon(a[2], 'objectwa', 'Dir::Nada' if a[0] == 'Minimizer' else None, tag=clase(a[0]))
        elif t == 'COLLECTION_OF': pon(a[1], 'collectionofwa', tag=clase('Collection'))
        elif t == 'COLLECTION': pon(a[1], 'collectionwa', tag=clase(a[0]))
        else: raise ValueError((c, t, a))
    return r
def description(c, is_class):
    if c not in defs: return
    r = described(c)
    arms = ' '.join(f'{i} => {d},' for i, (_, d) in enumerate(r) if d != 'Dir::Nada')
    out.extend([f'static {c}_description: [Miembro; {len(r)}] = [', *('    ' + m for m, _ in r), '];'])
    if is_class: out.extend([f'impl {c} {{', f'    pub fn v1_describe(&self) -> Option<Descr> {{ Some(&{c}_description) }}',
        f'    pub fn v1_miembro(&mut self, d: Descr, i: usize) -> Dir {{ if !misma(d, &{c}_description) {{ return self.base.v1_miembro(d, i) }} match i {{ {arms} _ => Dir::Nada }} }}', '}'])
    else: out.extend([f'impl Estructura for {c} {{', f'    fn describe(&self) -> Descr {{ &{c}_description }}', f'    fn miembro(&mut self, i: usize) -> Dir {{ match i {{ {arms} _ => Dir::Nada }} }}', '}',
        f'impl Campo for {c} {{ fn dir(&mut self) -> Dir {{ Dir::Estructura(self as *mut Self) }} }}'])
def declare(c, t, a):
    if t == 'OBJECT' and a[0] == 'Minimizer': return   # no es un dato (solo existe mientras se entrena la red); irá con dwtools/Minimizers
    name = fld(a[1] if t in ('ENUM', 'STRUCT', 'STRUCTVEC', 'STRUCT_SET', 'COLLECTION', 'COLLECTION_OF') else a[2] if t == 'OBJECT' else a[0])
    d = 'Default::default()'
    if t in SCALAR: ty = SCALAR[t][0]
    elif t in VECTOR: ty = f'Vec<{rtype(VECTOR[t])}>'
    elif t in MATRIX: ty = f'Mat<{rtype(MATRIX[t])}>'
    elif t in STRINGS: ty = 'Option<String>'
    elif t == 'STRING_VECTOR': ty = 'Vec<Option<String>>'
    elif t == 'ENUM': ty = a[0]
    elif t == 'STRUCT': ty = a[0]
    elif t == 'STRUCTVEC': ty = f'Vec<{a[0]}>'
    elif t == 'STRUCT_SET': ty, d = f'Vec<{a[0]}>', f'vec![Default::default(); {enums[a[2]]["MAX"] + 1}]'
    elif t == 'DOUBLE_SET': ty, d = 'Vec<f64>', f'vec![0.0; {enums[a[1]]["MAX"] + 1}]'
    elif VIVO(t, a): ty = 'Option<std::rc::Rc<dyn Data>>'
    elif t == 'OBJECT': ty = f'Option<Box<{a[0]}>>'
    elif t == 'COLLECTION': ty = f'Option<Box<{a[0]}>>'
    elif t == 'COLLECTION_OF': ty = f'CollectionOf<{a[2]}>'
    elif t == 'TRANSIENT_FOLDER': ty = 'std::path::PathBuf'
    else: raise ValueError((c, t, a))
    fields[c].append((name, ty, d))

# Un oo_OBJECT de clase Function guarda en realidad una de sus hijas (la grada de TextGridTierNavigator): se escribe como es y se lee como Function.
def VIVO(t, a): return t == 'OBJECT' and a[0] == 'Function'

def macro(c, mode, t, a, local=(), vivo=True):
    if vivo and VIVO(t, a):
        v, n = path(a[2]), f'"{a[2]}"'
        r = {'equal': f'if !equal_vivo(&{v}, &thee.{fld(a[2])}) {{ return false; }}', 'encode': f'if {v}.as_ref().is_some_and(|x| !x.dyn_can_write_as_encoding(encoding)) {{ return false; }}',
            'write_text': f'f.ex({v}.is_some(), &[{n}]); if let Some(x) = &{v} {{ x.dyn_write_text(f)?; }}', 'write_binary': f'f.bool8({v}.is_some()); if let Some(x) = &{v} {{ x.dyn_write_binary(f)?; }}'}.get(mode)
        if r: return r
        if mode != 'copy': return macro(c, mode, t, [a[0], a[1], a[2]], local, False).replace('= Some(x);', '= Some(std::rc::Rc::new(*x));')
    rd, tx = mode.startswith('read'), mode.endswith('text')
    if t == 'C++' and mode != 'declare':
        if c == 'Eigen2' and 'autoVEC evals' in a: raw_used.add('Eigen2'); return f'{EIGEN2}(self, || {"t.real()" if tx else "f.r64()"})?;'
        if a not in RAW: untranslated.setdefault((c, a), []).append(mode); return ''
        raw_used.add(a); r = RAW[a]
        for x in re.findall(r'pending\("(\w+)"\)', r):
            if (c, x) not in pend: pend.append((c, x))
        return r
    if t == 'FROM': return f'if fv >= {a[0]} {{' if rd else ''
    if t == 'ENDFROM': return '}' if rd else ''
    if t == 'VERSION_UNTIL': return f'if fv < {a[0]} {{'
    if t == 'VERSION_ELSE_UNTIL': return f'}} else if fv < {a[0]} {{'
    if t == 'VERSION_ELSE': return '} else {'
    if t == 'VERSION_END': return '}'
    i = 1 if t in ('ENUM', 'STRUCT', 'STRUCTVEC', 'STRUCT_SET', 'COLLECTION', 'COLLECTION_OF') else 2 if t == 'OBJECT' else 0
    x, n = a[i], f'"{a[i]}"'
    v = fld(x) if x in local else path(x)
    if mode == 'copy': return f'thee.{fld(x)} = {v}.clone();'
    if mode == 'equal':
        if t == 'OBJECT' or t == 'COLLECTION': return f'if !equal_objects(&{v}, &thee.{fld(x)}) {{ return false; }}'
        if t == 'COLLECTION_OF': return f'if !{v}.equal(&thee.{fld(x)}) {{ return false; }}'
        if t in STRINGS or t == 'STRING_VECTOR': return f'if !equal_strings(&{v}, &thee.{fld(x)}) {{ return false; }}'
        if (VECTOR.get(t) or MATRIX.get(t)) and rtype((VECTOR.get(t) or MATRIX.get(t))) == 'f64': return f'if !equal_f64(&{v}, &thee.{fld(x)}) {{ return false; }}'   # NUMequal
        return f'if {v} != thee.{fld(x)} {{ return false; }}'
    if mode == 'encode':
        if t in STRINGS or t == 'STRING_VECTOR': return f'if !encodable(&{v}, encoding) {{ return false; }}'
        if t == 'STRUCT': return f'if !{v}.can_write_as_encoding(encoding) {{ return false; }}'
        if t in ('STRUCTVEC', 'STRUCT_SET'): return f'if {v}.iter().any(|x| !x.can_write_as_encoding(encoding)) {{ return false; }}'
        if t in ('OBJECT', 'COLLECTION'): return f'if {v}.as_ref().is_some_and(|x| !x.v1_can_write_as_encoding(encoding)) {{ return false; }}'
        if t == 'COLLECTION_OF': return f'if {v}.at.iter().any(|x| !x.v1_can_write_as_encoding(encoding)) {{ return false; }}'
        if t == 'TRANSIENT_FOLDER': return 'return true;'
        assert t in SCALAR or t in VECTOR or t in MATRIX or t in ('ENUM', 'DOUBLE_SET'), t
        return ''
    src_, sig = ('t', 'read_text') if tx else ('f', 'read_binary')
    out_ = 'write_text' if tx else 'write_binary'
    if t in SCALAR:
        r = scalar(mode, t, v, f'&[{n}]')
        if not rd: return r
        if tx: r = r.replace('()?', f'().context(|| "\\"{x}\\" not read.".into())?')
        declared = next((ty for n_, ty, _ in fields[c] if n_ == fld(x)), SCALAR[t][0])   # una versión antigua puede leer otro tipo
        if declared != SCALAR[t][0]: r = f'({r}) != 0' if declared == 'bool' else f'({r}) as {declared}'
        return f'{v} = {r};'
    if t in STRINGS:
        w = STRINGS[t]
        if rd: return f'{v} = t.string().context(|| "String \\"{x}\\" not read.".into())?;' if tx else f'{v} = f.{w}()?;'
        return f'f.string(&{v}, &[{n}]);' if tx else f'f.{w}(&{v});'
    if t == 'ENUM':
        if rd: return f'{v} = {a[0]}(t.enumerated(|s| {a[0]}::value(s).0)?);' if tx else f'{v} = {a[0]}(f.e8({a[0]}::MIN.0, {a[0]}::MAX.0, "{a[0]}")?);'
        return f'f.enumerated({v}.text(), &[{n}]);' if tx else f'f.u8({v}.0 as i64);'
    if t in VECTOR:
        s = VECTOR[t]; k = size(a[1])
        if rd:
            r = scalar(mode, s, '', '')
            if tx: r = r.replace('()?', f'().context(|| format!("Could not read {x} [{{i}}]."))?', 1)
            return f'{{ let n = {k}; let mut v = Vec::new(); for i in 1..=n {{ v.push({r}); let _ = i; }} {v} = v; }}'
        chk = f'check({v}.len() == {k}, {n})?;'
        if tx: return chk + f' f.intro(&[{n}, " []: ", if {v}.is_empty() {{ "(empty)" }} else {{ "" }}]); for (i, x) in {v}.iter().enumerate() {{ ' + scalar(mode, s, '*x', f'&[{n}, " [", &(i + 1).to_string(), "]"]') + ' } f.exdent();'
        return chk + f' for x in &{v} {{ ' + scalar(mode, s, '*x', '') + ' }'
    if t in MATRIX:
        s = MATRIX[t]; r_, c_ = size(a[1]), size(a[2])
        if rd:
            r = scalar(mode, s, '', '')
            if tx: r = r.replace('()?', f'().context(|| format!("Could not read {x} [{{}}] [{{}}].", i / m.ncol + 1, i % m.ncol + 1))?', 1)
            return f'{{ let mut m = Mat::zero({r_}, {c_}); for i in 0..m.cells.len() {{ m.cells[i] = {r}; }} {v} = m; }}'
        chk = f'check({v}.nrow == {r_} && {v}.ncol == {c_}, {n})?;'
        if tx: return chk + (f' f.intro(&[{n}, " [] []: ", if {v}.nrow == 0 {{ "(empty)" }} else {{ "" }}]); for i in 1..={v}.nrow {{ let i_ = i.to_string(); f.intro(&[{n}, " [", &i_, "] []:"]); '
            f'for (j, x) in {v}.row(i).iter().enumerate() {{ ' + scalar(mode, s, '*x', f'&[{n}, " [", &i_, "] [", &(j + 1).to_string(), "]"]') + ' } f.exdent(); } f.exdent();')
        return chk + f' for x in &{v}.cells {{ ' + scalar(mode, s, '*x', '') + ' }'
    if t == 'STRING_VECTOR':
        k = size(a[1])
        if rd: return f'{{ let mut v = Vec::new(); for i in 1..={k} {{ v.push(' + (f't.string().context(|| format!("Element {{i}} of \\"{x}\\" not read."))?' if tx else 'f.w16()?') + f'); let _ = i; }} {v} = v; }}'
        chk = f'check({v}.len() == {k}, {n})?;'
        if tx: return chk + f' f.intro(&[{n}, " []: ", if {v}.is_empty() {{ "(empty)" }} else {{ "" }}]); for (i, x) in {v}.iter().enumerate() {{ f.string(x, &[{n}, " [", &(i + 1).to_string(), "]"]); }} f.exdent();'
        return chk + f' for x in &{v} {{ f.w16(x); }}'
    if t == 'DOUBLE_SET':
        if rd: return f'for i in 0..{v}.len() {{ {v}[i] = ' + (f't.real().context(|| format!("Element {{}} of \\"{x}\\" not read.", i + 1))?' if tx else 'f.r64()?') + '; }'
        if tx: return f'f.intro(&[{n}, " []:"]); for (i, x) in {v}.iter().enumerate() {{ f.r64(*x, &[{n}, " [", {a[1]}(i as i32).text(), "]"]); }} f.exdent();'
        return f'for x in &{v} {{ f.r64(*x); }}'
    if t == 'STRUCT':
        if rd: return f'{v}.{sig}({src_}, fv)?;'
        return f'f.intro(&[{n}, ":"]); {v}.{out_}(f)?; f.exdent();' if tx else f'{v}.{out_}(f)?;'
    if t == 'STRUCTVEC':
        k = size(a[2])
        if rd: return f'{{ let mut v = Vec::new(); for _ in 0..{k} {{ let mut x = {a[0]}::default(); x.{sig}({src_}, fv)?; v.push(x); }} {v} = v; }}'
        chk = f'check({v}.len() == {k}, {n})?;'
        if tx: return chk + f' f.intro(&[{n}, " []: ", if {v}.is_empty() {{ "(empty)" }} else {{ "" }}]); for (i, x) in {v}.iter().enumerate() {{ f.intro(&[{n}, " [", &(i + 1).to_string(), "]:"]); x.{out_}(f)?; f.exdent(); }} f.exdent();'
        return chk + f' for x in &{v} {{ x.{out_}(f)?; }}'
    if t == 'STRUCT_SET':
        if rd: return f'for x in &mut {v} {{ x.{sig}({src_}, fv)?; }}'
        if tx: return f'f.intro(&[{n}, " []:"]); for (i, x) in {v}.iter().enumerate() {{ f.intro(&[{n}, " [", {a[2]}(i as i32).text(), "]:"]); x.{out_}(f)?; f.exdent(); }} f.exdent();'
        return f'for x in &{v} {{ x.{out_}(f)?; }}'
    if t == 'OBJECT':
        ver = '0' if 'Melder_debug' in a[1] else a[1]   # Melder_debug == 25 es una opción de depuración
        if rd: return f'if {src_}.{"ex" if tx else "bool8"}()? {{ let mut x = Box::<{a[0]}>::default(); x.v1_{sig}({src_}, {ver}, &{a[0]}_class)?; {v} = Some(x); }}'
        return (f'f.ex({v}.is_some(), &[{n}]);' if tx else f'f.bool8({v}.is_some());') + f' if let Some(x) = &{v} {{ x.v1_{out_}(f)?; }}'
    if t == 'COLLECTION_OF':
        item, ver = a[2], a[3]
        if rd:
            k = 'number' if descends(item, 'SimpleDouble') else 'xmin'
            assert a[0] == 'OrderedOf' or a[0] == 'SortedSetOfDoubleOf' and (k == 'number' or descends(item, 'Function')), (c, a)
            add = 'at.push(x)' if a[0] == 'OrderedOf' else f'add_to_sorted_set(x, |x| x.{k})'
            return f'for _ in 0..{src_}.i32()? {{ let mut x = {item}::default(); x.v1_{sig}({src_}, {ver}, &{item}_class)?; {v}.{add}; }}'
        if tx: return f'f.integer({v}.at.len() as i64, &["{x}: size"]); for (i, x) in {v}.at.iter().enumerate() {{ f.intro(&[{n}, " [", &(i + 1).to_string(), "]:"]); x.v1_{out_}(f)?; f.exdent(); }}'
        return f'f.integer32({v}.at.len() as i64)?; for x in &{v}.at {{ x.v1_{out_}(f)?; }}'
    if t == 'COLLECTION':
        item, ver = a[2], a[3]
        assert collections_[a[0]] in ('OrderedOf', 'SortedSetOfStringOf'), a
        if rd: return f'{{ let mut all = Box::<{a[0]}>::default(); for _ in 0..{src_}.i32()? {{ let mut x = {item}::default(); x.v1_{sig}({src_}, {ver}, &{item}_class)?; all.add_item({a[0]}_class.collection.unwrap(), Box::new(x)); }} {v} = Some(all); }}'
        it = f'{v}.iter().flat_map(|x| &x.items).enumerate()'
        body = f'let x = x.as_any().downcast_ref::<{item}>().unwrap();'
        if tx: return f'f.integer({v}.as_ref().map_or(0, |x| x.items.len()) as i64, &["{x}: size"]); for (i, x) in {it} {{ {body} f.intro(&[{n}, " [", &(i + 1).to_string(), "]:"]); x.v1_{out_}(f)?; f.exdent(); }}'
        return f'f.integer32({v}.as_ref().map_or(0, |x| x.items.len()) as i64)?; for (_, x) in {it} {{ {body} x.v1_{out_}(f)?; }}'
    if t == 'TRANSIENT_FOLDER': return ''
    raise ValueError(f'macro desconocida oo_{t} en {c}')

HEAD = {'write_text': 'f: &mut TextOut', 'read_text': 't: &mut MelderReadText, fv: i32', 'write_binary': 'f: &mut BinOut', 'read_binary': 'f: &mut BinIn, fv: i32'}
out = ['// SPDX-License-Identifier: GPL-3.0-or-later', '//! Generado por genera.py desde los *_def.h de Praat 7.0.04 (8909a1f7e79738ce815e0171ad3685bdfc9f5ef7). No editar.',
       '#![allow(non_snake_case, non_upper_case_globals, unused_variables, unused_assignments, unused_mut, unused_parens, clippy::all)]',
       'use crate::describe::*;', 'use crate::enums::*;', 'use crate::manual;', 'use crate::thing::*;',
       'use praat_melder::{abcio::{BinIn, BinOut}, ftoa::double, readtext::MelderReadText, tensor::Mat, throw, writefile::TextOut, Context, R};', '']
def body(c, mode):
    lines, local = [], set()
    for t, a in defs[c]['code'].get(mode, []):
        if t == 'C++' and 'autoImage save' in a: local.add('dummySpectrogram')
        r = macro(c, mode, t, a, local)
        if t == 'C++' and 'dummySpectrogram = save' in a: local.clear()
        if r: lines.append('        ' + r)
    return lines
structs = [c for c in order if defs[c]['kind'] == 'STRUCT']
out += [f'impl Campo for {e} {{ fn dir(&mut self) -> Dir {{ Dir::Int(&mut self.0) }} }}' for e in enums] + ['']
status = {}
for c in structs + data:
    d = defs.get(c); fields[c] = []
    if d:
        for t, a in d['code']['declare']:
            if t in ('FROM', 'ENDFROM'): continue
            if t == 'C++': untranslated.setdefault((c, a), []).append('declare'); continue
            declare(c, t, a)
    fields[c] += EXTRA.get(c, [])
    is_class = c in data
    seen = {}
    for f in fields[c]: seen.setdefault(f[0], f)
    fields[c] = list(seen.values())
    out += [f'/// {d["file"] if d else "subclase sin campos propios en el archivo"}', '#[derive(Debug)]', f'pub struct {c} {{'] + ([f'    pub base: {parent[c]},'] if is_class else []) + [f'    pub {n}: {t},' for n, t, _ in fields[c]] + ['}']
    init = (['base: Default::default()'] if is_class else []) + [f'{n}: {v}' for n, _, v in fields[c]]
    out += [f'impl Default for {c} {{ fn default() -> Self {{ Self {{ {", ".join(init)} }} }} }}']
    description(c, is_class)
    if not is_class:
        out += [f'impl Clone for {c} {{', '    fn clone(&self) -> Self {', '        let mut thee = Self::default();', *body(c, 'copy'), '        thee', '    }', '}',
                f'impl PartialEq for {c} {{', '    fn eq(&self, thee: &Self) -> bool {', *body(c, 'equal'), '        true', '    }', '}', f'impl {c} {{',
                '    pub fn can_write_as_encoding(&self, encoding: u32) -> bool {', *body(c, 'encode'), '        true', '    }']
        for m in ('write_text', 'read_text', 'write_binary', 'read_binary'):
            out += [f'    pub fn {m}(&{"mut " if m[0] == "r" else ""}self, {HEAD[m]}) -> R<()> {{', *body(c, m), '        Ok(())', '    }']
        out += ['}', '']; continue
    P = parent[c]
    out += [f'impl std::ops::Deref for {c} {{ type Target = {P}; fn deref(&self) -> &{P} {{ &self.base }} }}', f'impl std::ops::DerefMut for {c} {{ fn deref_mut(&mut self) -> &mut {P} {{ &mut self.base }} }}']
    sem, version = implement.get(c, (P, 0))
    kind = f'Some(Kind::{collections_[c][:-2]})' if c in collections_ else 'None'
    out += [f'pub static {c}_class: ClassInfo = ClassInfo {{ name: "{c}", parent: Some(&{sem}_class), version: {version}, create: || Box::new({c}::default()), collection: {kind} }};', f'data_class!({c}, {c}_class{f", manual::{c}_repair" if (c, "repair") in manual else ""});', f'impl {c} {{']
    how = {}
    for m in ('copy', 'equal', 'encode', 'write_text', 'read_text', 'write_binary', 'read_binary'):
        h = 'a mano' if (c, CPP[m]) in manual else 'generado' if d and MODES[m][0] in included[d['short']] else 'heredado'
        if d and h == 'heredado' and d['code'].get(m) and implement.get(c): how['!' + m] = 1
        how[m] = h
        name = {'encode': 'can_write_as_encoding'}.get(m, m)
        if m == 'copy':
            sig, dele, end = f'&self, thee: &mut {c}', 'self.base.v1_copy(&mut thee.base);', None
        elif m == 'equal': sig, dele, end = f'&self, thee: &{c}) -> bool', 'if !self.base.v1_equal(&thee.base) { return false; }', 'true'
        elif m == 'encode': sig, dele, end = '&self, encoding: u32) -> bool', 'if !self.base.v1_can_write_as_encoding(encoding) { return false; }', 'true'
        elif m[0] == 'w': sig, dele, end = f'&self, {HEAD[m]}) -> R<()>', f'self.base.v1_{m}(f)?;', 'Ok(())'
        else: sig, dele, end = f'&mut self, {HEAD[m]}, ci: &ClassInfo) -> R<()>', f'self.base.v1_{m}({"t" if m == "read_text" else "f"}, fv, ci)?;', 'Ok(())'
        out.append(f'    pub fn v1_{name}({sig}' + (')' if m == 'copy' else '') + ' {')
        if h == 'a mano':
            args = {'w': 'self, f', 'r': f'self, {"t" if m == "read_text" else "f"}, fv, ci', 'c': 'self, thee', 'e': 'self, thee' if m == 'equal' else 'self, encoding'}[m[0]]
            out.append(f'        manual::{c}_{name}({args})'); end = None
        else:
            if h == 'generado' and m[0] == 'r': out.append('        check_version(fv, ci)?;')
            out.append('        ' + dele)
            if h == 'generado': out += body(c, m)
        if end: out.append('        ' + end)
        out.append('    }')
    out += ['}', '']; status[c] = how

assert not untranslated, 'C++ sin traducir:\n' + '\n'.join(f'{c} {m}: {a}' for (c, a), m in untranslated.items())

readable, alias = set(), {}
for n, t in files.items():
    if n.endswith('.cpp'):
        for m in re.finditer(r'Thing_recognizeClassesByName \(([^;{]*?)\);', strip(t)): readable |= {x.strip()[5:] for x in m[1].split(',') if x.strip().startswith('class')}
        for m in re.finditer(r'Thing_recognizeClassByOtherName \(class(\w+), *U"(\w+)"\);', t): alias[m[2]] = m[1]
readable_data = sorted(c for c in readable if c in data or c == 'Daata' or c in BASE.values())
out += ['/// Thing_recognizeClassesByName: clases que Praat acepta al leer un archivo.', f'pub static READABLE: &[&ClassInfo] = &[{", ".join("&" + c + "_class" for c in readable_data)}];',
        '/// Thing_recognizeClassByOtherName: nombres antiguos.', f'pub static ALIASES: &[(&str, &ClassInfo)] = &[{", ".join(f"({chr(34)}{k}{chr(34)}, &{v}_class)" for k, v in sorted(alias.items()) if v in data)}];']
(p / 'src/clases.rs').write_text('\n'.join(out) + '\n', encoding='utf8')

# ---------- objetos de muestra para las pruebas ----------
def fill(c, t, a):
    if t == 'C++' or t.startswith(('VERSION', 'TRANSIENT', 'FROM', 'ENDFROM')): return RAW[a] if t == 'C++' and a in ('}', 'if (! onlyReals) {') else ''
    i = 1 if t in ('ENUM', 'STRUCT', 'STRUCTVEC', 'STRUCT_SET', 'COLLECTION', 'COLLECTION_OF') else 2 if t == 'OBJECT' else 0
    v = path(a[i]); many = lambda e, x: f'{v} = (0..{e}).map(|_| {x}).collect();'
    one = lambda s: '(g.real(), g.real())' if s == 'COMPLEX' else {'i': f'g.small() as {SCALAR[s][0]}', 'u': f'g.small() as {SCALAR[s][0]}', 'b': 'g.flip()', 'f': 'g.real32()' if s in ('FLOAT',) or s.startswith('obs') else 'g.real()'}[SCALAR[s][0][0]]
    if t in SCALAR:
        special = {'xmin': '0.0', 'xmax': '4.0', 'ymin': '0.0', 'ymax': '4.0', 'nx': '3', 'ny': '2', 'dx': '1.0', 'dy': '1.0', 'x1': '0.5', 'y1': '0.5', 'numberOfUnits': '2'}.get(a[0])
        return f'{v} = {special if special else one(t)};'
    if t in STRINGS or t == 'STRING_VECTOR': return f'{v} = g.string();' if t in STRINGS else many(size(a[1]), 'g.string()')
    if t == 'ENUM': return f'{v} = {a[0]}(g.between({a[0]}::MIN.0, {a[0]}::MAX.0));'
    if t in VECTOR: return many(size(a[1]), one(VECTOR[t]))
    if t in MATRIX: return f'{v} = Mat::zero({size(a[1])}, {size(a[2])}); for x in &mut {v}.cells {{ *x = {one(MATRIX[t])}; }}'
    if t == 'DOUBLE_SET': return f'for x in &mut {v} {{ *x = g.real(); }}'
    if t == 'STRUCT': return f'{v}.fill(g);'
    if t == 'STRUCT_SET': return f'for x in &mut {v} {{ x.fill(g); }}'
    if t == 'STRUCTVEC': return many(size(a[2]), f'{{ let mut x = {a[0]}::default(); x.fill(g); x }}')
    if VIVO(t, a): return f'{{ let mut x = {a[0]}::default(); x.fill(g); {v} = Some(std::rc::Rc::new(x)); }}'
    if t == 'OBJECT': return f'{{ let mut x = Box::<{a[0]}>::default(); x.fill(g); {v} = Some(x); }}'
    if t == 'COLLECTION': return f'{{ let mut x = Box::<{a[0]}>::default(); x.fill(g); {v} = Some(x); }}'
    if t == 'COLLECTION_OF':
        k = '' if a[0] == 'OrderedOf' else f' {v}.at.sort_by(|a, b| a.{"number" if descends(a[2], "SimpleDouble") else "xmin"}.total_cmp(&b.{"number" if descends(a[2], "SimpleDouble") else "xmin"}));'
        return f'for _ in 0..2 {{ let mut x = {a[2]}::default(); x.fill(g); {v}.at.push(x); }}{k}'
    raise ValueError(t)
smp = ['// SPDX-License-Identifier: GPL-3.0-or-later', '//! Generado por genera.py: objetos de muestra de cada clase, para las pruebas. No editar.', '#![allow(non_snake_case, unused_variables, unused_parens, clippy::all)]',
       'use crate::{clases::*, enums::*, muestra::{fix, Azar}, thing::*};', 'use praat_melder::tensor::Mat;', '']
def item_of(c):
    while c and c not in items_of: c = parent.get(c)
    return items_of.get(c)
for c in structs + data:
    lines = [fill(c, t, a) for t, a in (defs[c]['code'].get('write_text', []) if c in defs else [])]
    smp += [f'impl {c} {{ pub fn fill(&mut self, g: &mut Azar) {{']
    if c in data and parent[c] != 'Daata' and parent[c] not in BASE.values(): smp.append('    self.base.fill(g);')
    smp += ['    ' + x for x in lines if x]
    it = item_of(c) if c in data and c in collections_ else None
    if it in data and it != 'Daata' and not descends(parent[c], c): smp.append(f'    if self.items.is_empty() {{ for _ in 0..2 {{ let mut x = Box::<{it}>::default(); x.fill(g); self.items.push(x); }} }}')
    if c in data: smp.append('    fix(self);')
    smp.append('} }')
smp += ['pub fn sample(class: &str, g: &mut Azar) -> Option<Box<dyn Data>> { Some(match class {', *(f'    "{c}" => {{ let mut x = Box::<{c}>::default(); x.fill(g); x }}' for c in readable_data if c in data), '    _ => return None', '}) }']
(p / 'src/muestras.rs').write_text('\n'.join(smp) + '\n', encoding='utf8')

editors = {c for c in readable if not descends(c, 'Daata')}
missing = sorted(readable - set(readable_data) - editors)
odd = {c: [m[1:] for m in h if m[0] == '!'] for c, h in status.items() if any(m[0] == '!' for m in h)}
hand = sorted(f'{c}: {", ".join(m for m, v in h.items() if v == "a mano")}' for c, h in status.items() if 'a mano' in h.values())
md = ['# Objetos de Praat en Rust', '', 'Generado por `genera.py`; no editar.', '',
      f'- Clases de datos: {len(data)} (de ellas, {sum(c in defs for c in data)} con `_def.h` propio) y {len(structs)} estructuras; {len(enums)} enumeraciones.',
      f'- Clases que Praat reconoce al abrir un archivo: {len(readable) - len(editors)}; aquí {len(readable_data)}.', '',
      '## Falta', '', '| Clase | Motivo |', '|---|---|',
      *(f'| {c} | tiene datos propios fuera de su `_def.h`; se traduce con su módulo{" (Praat la lee por su nombre)" if c in missing else ""} |' for c in sorted(blocked)),
      *(f'| {c} | falta traducir `{x}`, que se usa al leer |' for c, x in pend), '',
      '## Métodos escritos a mano en Praat y traducidos a mano', '', *(f'- {x}' for x in hand), '',
      '## Rarezas conservadas', '', *(f'- {c}: Praat define en `_def.h` los campos para {", ".join(m)}, pero no incluye ese método; se hereda el del padre.' for c, m in odd.items()),
      *(f'- `{x}` no lo usa ningún archivo de Praat.' for x in unused), '']
(p / 'PENDIENTE.md').write_text('\n'.join(md), encoding='utf8')
print('\n'.join(md[4:6])); print('sin módulo:', sorted(blocked)); print('leíbles que faltan:', missing); print('a mano:', hand); print('raros:', odd, unused)
print('C++ de la tabla sin usar:', [x[:70] for x in RAW if x not in raw_used])
