# dwtools/KlattGrid, Resonator y KlattTable
def nombre_orden(c): return ''.join((' ' + x.lower()) if x.isupper() else x for x in c).strip()
CAPAS = {'Pitch': (0.0, 150.0), 'VoicingAmplitude': (70.0, 88.8), 'Flutter': (0.25, 1.0), 'Power1': (2.5, 1.5), 'Power2': (5.5, 3.6), 'OpenPhase': (0.5, 0.0), 'CollisionPhase': (0.04, 0.0), 'DoublePulsing': (0.3, 1.0), 'SpectralTilt': (0.0, 12.0), 'AspirationAmplitude': (30.0, 40.5), 'BreathinessAmplitude': (20.0, -5.0), 'FricationAmplitude': (40.0, 33.3), 'FricationBypass': (-10.0, 7.0)}
TIPOS = {'Oral': ('Oral formant', 'oral formant'), 'Nasal': ('Nasal formant', 'nasal formant'), 'Frication': ('Frication formant', 'frication formant'), 'Tracheal': ('Tracheal formant', 'tracheal formant'), 'NasalAnti': ('Nasal antiformant', 'nasal antiformant'), 'TrachealAnti': ('Tracheal antiformant', 'tracheal antiformant'), 'Delta': ('Delta formant', 'delta formant')}
CON_A = ('Oral', 'Nasal', 'Frication', 'Tracheal'); MK, CK, QK = 'MODIFY_KlattGrid_', C1 + 'KlattGrid_', Q1 + 'KlattGrid_'
nuevos = []
for a in ((0.0, 1.0, 6, 1, 1, 6, 1, 1, 1), (-0.5, 0.25, 3, 2, 0, 0, 0, 2, 4), (0.0, 0.3, 0, 0, 0, 0, 0, 0, 0)): nuevos.append(caso('CREATE_ONE__KlattGrid_create', 'KlattGrid_create', [], 'Create KlattGrid', ('x', *a), a))
vocales = [caso('CREATE_ONE__KlattGrid_createFromVowel', 'KlattGrid_createFromVowel', [], 'Create KlattGrid from vowel', ('x', *a), a) for a in ((0.4, 125.0, 800.0, 50.0, 1200.0, 50.0, 2300.0, 100.0, 2800.0, 0.05, 1000.0), (0.2, 217.3, 300.0, 61.0, 0.0, 50.0, 2300.0, 100.0, 0.0, 0.07, 0.0), (0.33, 99.9, 500.0, 80.0, 1500.0, 90.0, 2500.0, 100.0, 3500.0, 0.1, 1100.5))]
ks = [dato(f'kg{i}', 'KlattGrid_sintetico', i, d, np) for i, (d, np) in enumerate(((0.3, 4), (0.25, 1), (0.2, 3), (0.31, 7), (0.15, 2), (0.4, 12)), 1)]
ke = caso('CREATE_ONE__KlattGrid_createExample', 'KlattGrid_createExample', [], 'Create KlattGrid example')
for k, x in enumerate((ks[0], ks[3], nuevos[0], ke)):
    t0 = 0.0 if k != 1 else 0.3
    for c, (u, v) in CAPAS.items():
        t = nombre_orden(c)
        for q in (t0 + 0.05, t0 + 0.2123, -3.0, 77.0): valor(f'{QK}get{c}AtTime', f'KlattGrid_get{c}AtTime', x, f'Get {t} at time...', (q,))
        for q, z in ((t0 + 0.111, u), (t0 + 0.25, v)): y = cambia(f'{MK}add{c}Point', f'KlattGrid_add{c}Point', x, f'Add {t} point', (q, z))
        for w in ((t0 + 0.05, t0 + 0.2), (t0 + 0.111, t0 + 0.25), (5.0, 9.0), (-9.0, 9.0)): cambia(f'{MK}remove{c}Points', f'KlattGrid_remove{c}Points', y, f'Remove {t} points', w)
        e = caso(f'{CK}extract{c}Tier', f'KlattGrid_extract{c}Tier', y, f'Extract {t} tier')
        for z in (x, nuevos[1]): caso(f'{MK}replace{c}Tier', f'KlattGrid_replace{c}Tier', [z, e], f'Replace {t} tier', tipo='primero')
    for T_, (T, t) in TIPOS.items():
        for q in (t0 + 0.05, t0 + 0.2123):
            for i in (1, 2, 9):
                for F, G in (('Frequency', 'Formant'), ('Bandwidth', 'Bandwidth'), *([('Amplitude', 'Amplitude')] if T_ in CON_A else [])):
                    valor(f'{QK}get{T_}Formant{F}AtTime', f'KlattGrid_get{G}AtTime', x, f'Get {t} {F.lower()} at time...', (i, q), (i, q, T))
                    y = cambia(f'{MK}add{T_}Formant{F}Point', f'KlattGrid_add{G}Point', x, f'Add {t} {F.lower()} point', (i, q, 432.1 * q), (i, q, 432.1 * q, T))
                    for w in ((q, q), (0.0, q)): cambia(f'{MK}remove{T_}Formant{F}Points', f'KlattGrid_remove{G}Points', y, f'Remove {t} {F.lower()} points', (i, *w), (i, *w, T))
                    if k == 0: valor(f'{QK}get{G}AtTime', f'KlattGrid_get{G}AtTime', x, f'Get {G.lower()} at time...', (T, i, q), (i, q, T)); y = cambia(f'{MK}add{G}Point', f'KlattGrid_add{G}Point', x, f'Add {G.lower()} point', (T, i, q, 99.9), (i, q, 99.9, T)); cambia(f'{MK}remove{G}Points', f'KlattGrid_remove{G}Points', y, f'Remove {G.lower()} points between', (T, i, 0.0, q), (i, 0.0, q, T))
        for p_ in (0, 1, 2, 3, 40):   # la orden de quitar una capa de amplitud quita en Praat el formante entero
            for h, H, a_, z in (('add', 'Add', 'Formant', ''), ('remove', 'Remove', 'Formant', ''), ('add', 'Add', 'FormantFrequencyAndBandwidthTiers', ' frequency and bandwidth tiers'), ('remove', 'Remove', 'FormantFrequencyAndBandwidthTiers', ' frequency and bandwidth tiers'), *([('add', 'Add', 'FormantAmplitudeTier', ' amplitude tier'), ('remove', 'Remove', 'FormantAmplitudeTier', ' amplitude tier')] if T_ in CON_A else [])):
                cambia(f'{MK}{h}{T_}{a_}', 'KlattGrid_removeFormant' if (h, a_) == ('remove', 'FormantAmplitudeTier') else f'KlattGrid_{h}{a_}', x, f'{H} {t}{z}', (p_,), (p_, T))
            if k == 0: cambia(MK + 'addFormantAndBandwidthTier', 'KlattGrid_addFormantFrequencyAndBandwidthTiers', x, 'Add formant and bandwidth tier', (T, p_), (p_, T))
        g = caso(f'{CK}extract{T_}FormantGrid', 'KlattGrid_extractDeltaFormantGrid' if T_ == 'Delta' else 'KlattGrid_extractFormantGrid', x, f'Extract {t} grid', (), () if T_ == 'Delta' else (T,))
        if k == 0: caso(CK + 'extractFormantGrid', 'KlattGrid_extractFormantGrid', x, 'Extract formant grid', (T,))
        for z in (nuevos[2], ks[0]) if not (k == 3 and T_.startswith('Tracheal')) else ():   # sin capas traqueales no hay qué poner
            caso(f'{MK}replace{T_}FormantGrid', 'KlattGrid_replaceDeltaFormantGrid' if T_ == 'Delta' else 'KlattGrid_replaceFormantGrid', [z, g], f'Replace {t} grid', (), () if T_ == 'Delta' else (T,), tipo='primero')
            if k == 0: caso(MK + 'replaceFormantGrid', 'KlattGrid_replaceFormantGrid', [z, g], 'Replace formant grid', (T,), tipo='primero')
        if T_ in CON_A:
            for i in (1, 2, 9):
                g = caso(f'{CK}extract{T_}FormantAmplitudeTier', 'KlattGrid_extractAmplitudeTier', x, f'Extract {t} amplitude tier', (i,), (i, T))
                if k == 0: caso(CK + 'extractAmplitudeTier', 'KlattGrid_extractAmplitudeTier', x, 'Extract amplitude tier', (T, i), (i, T))
                if (i == 1 or k < 2 and i < 9) and not (k == 3 and T_ == 'Tracheal'):
                    for j in (1, 2, 9):
                        caso(f'{MK}replace{T_}FormantAmplitudeTier', 'KlattGrid_replaceAmplitudeTier', [x, g], f'Replace {t} amplitude tier', (j,), (j, T), tipo='primero')
                        if k == 0: caso(MK + 'replaceAmplitudeTier', 'KlattGrid_replaceAmplitudeTier', [x, g], 'Replace amplitude tier', (T, j), (j, T), tipo='primero')
    for i in (1, 2, 5):
        for G in ('Formant', 'Bandwidth'):
            valor(f'{QK}getDelta{G}AtTime', f'KlattGrid_getDelta{G}AtTime', x, f'Get delta {G.lower()} at time...', (i, t0 + 0.1)); y = cambia(f'{MK}addDelta{G}Point', f'KlattGrid_addDelta{G}Point', x, f'Add delta {G.lower()} point', (i, t0 + 0.1, 33.3))
            cambia(f'{MK}removeDelta{G}Points', f'KlattGrid_removeDelta{G}Points', y, f'Remove delta {G.lower()} points between', (i, 0.0, t0 + 0.1))
SEM = dict(antes='random_initializeWithSeedUnsafelyButPredictably (5)')
fmt = lambda *n: (1.0, *n)
SI, NO = True, False; FL = ('Powers in tiers', 't^2-t^3', 't^3-t^4')
for k, x in enumerate((*ks, *vocales, nuevos[0], nuevos[2], ke)):
    caso(CK + 'extractPointProcess_glottalClosures', 'KlattGrid_extractPointProcess_glottalClosures', x, 'Extract PointProcess (glottal closures)')
    for f in (0.1, -1.0, 0.0, 0.3, 0.499): caso(CK + 'to_oralFormantGrid_openPhases', 'KlattGrid_to_oralFormantGrid_openPhases', x, 'Extract oral formant grid (open phases)', (f,))
    caso(CK + 'to_Sound', 'KlattGrid_to_Sound', x, 'To Sound', **SEM)
    if x == ke: continue
    for a in ((SI, SI, SI, SI, SI, FL[0], SI, SI, SI), (SI, NO, SI, NO, SI, FL[1], NO, NO, NO), (SI, SI, NO, SI, NO, FL[2], SI, NO, SI), (NO, NO, NO, NO, NO, FL[0], NO, SI, NO), (NO, NO, NO, NO, NO, FL[0], NO, NO, NO), (SI, NO, NO, NO, NO, FL[0], NO, NO, SI)):
        for fs in ((44100.0, 8000.0) if k < 3 else (16000.0,)):
            caso(CK + 'to_Sound_phonation', 'KlattGrid_to_Sound_phonation', x, 'To Sound (phonation)', (fs, *a), **SEM)
            for M in ('Cascade', 'Parallel'):
                for r in ((1, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 6, SI), (2, 3, 1, 2, 2, 2, 1, 2, 1, 2, 1, 3, 1, 3, 3, 4, NO), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, SI))[:3 if k < 6 else 1]:
                    caso(CK + 'to_Sound_special', 'KlattGrid_to_Sound_special', x, 'To Sound (special)', (0.0, 0.0, fs, k % 2 == 0, *a, M, *r), **SEM)
for i, d in enumerate((0.3, 0.25, 0.2), 1):
    s_ = dato(f'sk{i}', 'sintetico', 16000.0, int(16000 * d), 1, i)
    for M in ('Cascade', 'Parallel'):
        for z in ([s_, ks[0]], [s_, nuevos[2]], [s_, vocales[1]]): caso('CONVERT_ONE_AND_ONE_TO_ONE__Sound_KlattGrid_filterByVocalTract', 'Sound_KlattGrid_filterByVocalTract', z, 'Filter by vocal tract', (M,))
kt = caso('CREATE_ONE__KlattTable_createExample', 'KlattTable_createExample', [], 'Create KlattTable example')
tt = caso(C1 + 'KlattTable_to_Table', 'KlattTable_to_Table', kt, 'To Table'); caso(C1 + 'Table_to_KlattTable', 'Table_to_KlattTable', tt, 'To KlattTable')
import random as _r2; _r2.seed(9)
LO = (900, 50, 300, 50, 900, 50, 2000, 50, 3000, 100, 4000, 100, 5000, 100, 260, 50, 260, 50, 0, 20, 0, 0, 0, 0, 0, 60, 0, 60, 0, 60, 0, 60, 0, 60, 0, 60, 0, 0, 0, 50); HI = (2500, 70, 800, 200, 1900, 200, 2900, 300, 3900, 400, 4900, 400, 6500, 900, 500, 300, 500, 300, 70, 60, 80, 24, 80, 40, 80, 500, 80, 500, 80, 500, 80, 500, 80, 500, 80, 500, 80, 80, 70, 80)
tablas_k = [kt]
for j in range(4):
    q = _idx / f'klatt{j}.txt'; fs_ = [[0 if j == 1 and c in (3, 5, 9) else 0 if j == 2 and c == 0 and f_ % 7 == 3 else _r2.randint(LO[c], HI[c]) for c in range(40)] for f_ in range(30)]
    q.write_text('\n'.join(' '.join(map(str, f_)) for f_ in fs_) + '\n', newline='\n')
    tablas_k.append(caso('READ_ONE__KlattTable_readFromRawTextFile', 'KlattTable_readFromRawTextFile', [], 'Read KlattTable from raw text file', (q.as_posix(),)))
for j, x in enumerate(tablas_k):
    for d in (0.002, 0.005): g = caso(C1 + 'KlattTable_to_KlattGrid', 'KlattTable_to_KlattGrid', x, 'To KlattGrid', (d,))
    if j: caso(CK + 'to_Sound', 'KlattGrid_to_Sound', g, 'To Sound', **SEM)
    for f_, M, nf, d, V, O in ((16000.0, 'cascade', 5, 0.005, 'natural', 'all-excitations'), (16000.0, 'parallel', 6, 0.005, 'natural', 'all-excitations'), (11025.0, 'cascade', 8, 0.0033, 'impulsive', 'all-excitations'), *(((16000.0, 'cascade', 6, 0.005, 'natural', o_) for o_ in ('sound', 'voicing', 'aspiration', 'frication', 'cascade-glottal-output', 'parallel-glottal-output', 'bypass-output')) if j == 1 else ())):
        caso(C1 + 'KlattTable_to_Sound', 'KlattTable_to_Sound', x, 'To Sound', (f_, M, nf, d, 0.0, V, O), (f_, M, nf, d, 0.0, V, O))
