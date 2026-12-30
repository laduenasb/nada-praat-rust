# SPDX-License-Identifier: GPL-3.0-or-later
"""Dibuja una señal sintética en memoria, sin reproducirla ni guardarla."""
from comparar_eps import compara

ONDA = 'Create Sound from formula: "sonda", 1, 0, 0.02, 8000, ~ 0.8 * sin(2*pi*250*x)\n'
CASOS = {
    modo: ONDA + f'Draw: 0, 0, -1, 1, "no", "{modo}"'
    for modo in ('curve', 'bars', 'poles', 'speckles')
}
CASOS['ejes'] = ONDA + 'Draw: 0, 0, -1, 1, "yes", "curve"'
BARRIDO = 'Create Sound from formula: "barrido", 1, 0, 0.3, 8000, ~ 0.5 * sin(2*pi*(180*x+120*x*x))\n'
CASOS['altura'] = BARRIDO + 'To Pitch: 0.01, 75, 600\nDraw: 0, 0, 0, 500, "yes"'
CASOS['intensidad'] = BARRIDO + 'To Intensity: 100, 0, "yes"\nDraw: 0, 0, 50, 100, "yes"'
CASOS['espectrograma'] = BARRIDO + ('To Spectrogram: 0.01, 4000, 0.01, 40, "Gaussian"\n'
                                  'Paint: 0, 0, 0, 4000, 100, "yes", 50, 6, 0, "yes"')

if __name__ == '__main__':
    raise SystemExit(compara(CASOS))
