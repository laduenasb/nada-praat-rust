# SPDX-License-Identifier: GPL-3.0-or-later
"""Modelos de Whisper inventados (pesos al azar, formato ggml de verdad) para comparar con Praat sin ningún modelo real en el PC.
modelo(ruta, tipo, …) escribe uno. Los tipos cuantizados llevan octetos al azar con escalas razonables."""
import struct
import numpy as np
FTYPE = {'f32': 0, 'f16': 1, 'q4_0': 2, 'q4_1': 3, 'q8_0': 7, 'q5_0': 8, 'q5_1': 9, 'q2_k': 10, 'q3_k': 11, 'q4_k': 12, 'q5_k': 13, 'q6_k': 14}
TIPO = {'f32': 0, 'f16': 1, 'q4_0': 2, 'q4_1': 3, 'q5_0': 6, 'q5_1': 7, 'q8_0': 8, 'q2_k': 10, 'q3_k': 11, 'q4_k': 12, 'q5_k': 13, 'q6_k': 14}
# Bloque, octetos, dónde van los números de 16 bits y cuánto valen para una desviación de 1
FORMA = {'q4_0': (32, 18, [(0, .22)]), 'q4_1': (32, 20, [(0, .22), (2, -1.65)]), 'q5_0': (32, 22, [(0, .11)]), 'q5_1': (32, 24, [(0, .11), (2, -1.7)]), 'q8_0': (32, 34, [(0, .0135)]),
         'q2_k': (256, 84, [(80, .1), (82, .15)]), 'q3_k': (256, 110, [(108, .025)]), 'q4_k': (256, 144, [(0, .0063), (2, .047)]), 'q5_k': (256, 176, [(0, .0031), (2, .048)]), 'q6_k': (256, 210, [(208, .0007)])}

def datos(r, tipo, n0, n1, s):
    """n1 filas de n0 pesos con desviación s."""
    if tipo in ('f32', 'f16'): return (r.standard_normal(n0 * n1) * s).astype('<f4' if tipo == 'f32' else '<f2').tobytes()
    b, oct_, esc = FORMA[tipo]; assert n0 % b == 0
    x = r.integers(0, 256, (n0 // b * n1, oct_), np.uint8)
    for i, v in esc: x[:, i:i + 2] = np.frombuffer((v * s * r.uniform(.7, 1.3, len(x))).astype('<f2').tobytes(), np.uint8).reshape(-1, 2)
    return x.tobytes()

def vocabulario(r, n):
    v = [bytes([i]) for i in range(256)]
    v += [x.encode() for x in ' - ( [ (risa) [música] . , ! ? ... 。 ！ -- \' \'s "'.split()] + [b' -', b' (', b' ...', b" '", b' (ruido)', b' 1', b'20', b' 3.5', 'é'.encode(), ' ñu'.encode(), ' 日'.encode(), '本'.encode()[:2], '本'.encode()[2:], b' \xc3', b'\xa1x', b'a\0b']
    sil = 'ka ga da ra sa ni pa ma dha re ba ta la o i an el es que por me ti gu ña ló str ing tion the'.split()
    while len(v) < n:
        w = ''.join(r.choice(sil) for _ in range(r.integers(1, 4))); u = r.random()
        if u < .1: w = w.capitalize()
        if u > .92: w += str(r.choice(['.', ',', '!', '?']))
        v.append(((' ' if r.random() < .75 else '') + w).encode())
    return v

def modelo(ruta, tipo='f16', semilla=1, n_vocab=51865, estado=96, cabezas=6, capas=4, n_mels=80, ctx=1500, texto=448, fuerza=3., magia=0x67676d6c, ftype=None, quita=0, cambia=None, corta=0, vacio=False):
    r = np.random.default_rng(semilla); f = open(ruta, 'wb'); i = lambda *x: f.write(struct.pack('<%di' % len(x), *x))
    i(magia, n_vocab, ctx, estado, cabezas, capas, texto, estado, cabezas, capas, n_mels, FTYPE[tipo] + 2000 * (tipo[0] == 'q') if ftype is None else ftype, n_mels, 201)
    # Filtros triangulares
    c = np.linspace(0, 200, n_mels + 2) ** 1.3 / 200 ** .3; k = np.arange(201)
    f.write(np.stack([np.clip(np.minimum((k - c[j]) / (c[j + 1] - c[j]), (c[j + 2] - k) / (c[j + 2] - c[j + 1])), 0, None) / 40 for j in range(n_mels)]).astype('<f4').tobytes())
    v = vocabulario(r, 50257 if n_vocab >= 51865 else 50256); i(len(v))
    for w in v: f.write(struct.pack('<I', len(w)) + w)
    T = []; m = estado
    def t(n, tp, ne, s, b=0.): T.append((n, tp, ne, s, b))
    def bloque(p, cruz):
        for a in ('attn', 'cross_attn')[:1 + cruz]:
            t(f'{p}.{a}_ln.weight', 'f32', [m], .2, 1); t(f'{p}.{a}_ln.bias', 'f32', [m], .1)
            for q in ('query', 'key', 'value', 'out'):
                t(f'{p}.{a}.{q}.weight', tipo, [m, m], 2 / m ** .5)
                if q != 'key': t(f'{p}.{a}.{q}.bias', 'f32', [m], .1)
        t(f'{p}.mlp_ln.weight', 'f32', [m], .2, 1); t(f'{p}.mlp_ln.bias', 'f32', [m], .1)
        t(f'{p}.mlp.0.weight', tipo, [m, 4 * m], 1 / m ** .5); t(f'{p}.mlp.0.bias', 'f32', [4 * m], .1); t(f'{p}.mlp.2.weight', tipo, [4 * m, m], .7 / m ** .5); t(f'{p}.mlp.2.bias', 'f32', [m], .1)
    cv = 'f32' if tipo == 'f32' else 'f16'
    t('encoder.positional_embedding', 'f32', [m, ctx], .5); t('encoder.conv1.weight', cv, [3, n_mels, m], .1); t('encoder.conv1.bias', 'f32', [1, m], .1); t('encoder.conv2.weight', cv, [3, m, m], .1); t('encoder.conv2.bias', 'f32', [1, m], .1)
    for l in range(capas): bloque(f'encoder.blocks.{l}', False)
    t('encoder.ln_post.weight', 'f32', [m], .2, 1); t('encoder.ln_post.bias', 'f32', [m], .1)
    t('decoder.positional_embedding', 'f32', [m, texto], .5); t('decoder.token_embedding.weight', tipo, [m, n_vocab], fuerza / m ** .5)
    for l in range(capas): bloque(f'decoder.blocks.{l}', True)
    t('decoder.ln.weight', 'f32', [m], .2, 1); t('decoder.ln.bias', 'f32', [m], .1)
    if quita: T = T[:-quita]
    if vacio: T = []
    for n, tp, ne, s, b in T:
        n0, n1 = ne[0], int(np.prod(ne[1:])); d = datos(r, tp, n0, n1, s)
        if b: d = (np.frombuffer(d, '<f4') + np.float32(b)).tobytes()
        if cambia and cambia[0] == n: n, ne = cambia[1], cambia[2] or ne
        i(len(ne), len(n), TIPO[tp], *ne); f.write(n.encode()); f.write(d)
    if corta: f.truncate(f.tell() - corta)
    f.close()
