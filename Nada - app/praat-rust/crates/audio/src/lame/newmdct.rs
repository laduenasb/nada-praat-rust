// external/lame/newmdct.c y newmdct.h — Praat 7.0.04
/*
 *      MP3 window subband -> subband filtering -> mdct routine
 *
 *      Copyright (c) 1999-2000 Takehiro Tominaga
 *      New Modified DCT include file
 *      Copyright (c) 1999 Takehiro TOMINAGA
 *
 * This library is free software; you can redistribute it and/or
 * modify it under the terms of the GNU Library General Public
 * License as published by the Free Software Foundation; either
 * version 2 of the License, or (at your option) any later version.
 *
 * This library is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
 * Library General Public License for more details.
 *
 * You should have received a copy of the GNU Library General Public
 * License along with this library; if not, write to the
 * Free Software Foundation, Inc., 59 Temple Place - Suite 330,
 * Boston, MA 02111-1307, USA.
 */
/*
 *         Special Thanks to Patrick De Smet for your advices.
 */
/* $Id: newmdct.c,v 1.39 2011/05/07 16:05:17 rbrito Exp $ */
#![allow(non_upper_case_globals)]
use super::tipos::*;
#[allow(unused_imports)]
use super::tables;

const NS: usize = 12;
const NL: usize = 36;

// En cada fila, los primeros 16 coeficientes comparten el multiplicador.
// El redondeo a FLOAT se realiza después de la división.
const fn fila(m: f64, v: [f64; 16], p: f64, q: f64) -> [FLOAT; 18] {
    let mut r = [0.0; 18];
    let mut i = 0;
    while i < 16 {
        r[i] = (v[i] * m / 2.384e-06) as FLOAT;
        i += 1;
    }
    r[16] = p as FLOAT;
    r[17] = q as FLOAT;
    r
}

const enwindow: [FLOAT; 285] = {
    let filas = [
        fila(0.740951125354959, [
            -4.77e-07, 1.03951e-04, 9.53674e-04, 2.841473e-03,
            3.5758972e-02, 3.401756e-03, 9.83715e-04, 9.9182e-05,
            1.2398e-05, 1.91212e-04, 2.283096e-03, 1.6994476e-02,
            -1.8756866e-02, -2.630711e-03, -2.47478e-04, -1.4782e-05,
        ], 9.063471690191471e-01, 1.960342806591213e-01),
        fila(0.773010453362737, [
            -4.77e-07, 1.05858e-04, 9.30786e-04, 2.521515e-03,
            3.5694122e-02, 3.643036e-03, 9.91821e-04, 9.6321e-05,
            1.1444e-05, 1.65462e-04, 2.110004e-03, 1.6112804e-02,
            -1.9634247e-02, -2.803326e-03, -2.77042e-04, -1.6689e-05,
        ], 8.206787908286602e-01, 3.901806440322567e-01),
        fila(0.803207531480645, [
            -4.77e-07, 1.07288e-04, 9.02653e-04, 2.174854e-03,
            3.5586357e-02, 3.858566e-03, 9.95159e-04, 9.3460e-05,
            1.0014e-05, 1.40190e-04, 1.937389e-03, 1.5233517e-02,
            -2.0506859e-02, -2.974033e-03, -3.07560e-04, -1.8120e-05,
        ], 7.416505462720353e-01, 5.805693545089249e-01),
        fila(0.831469612302545, [
            -4.77e-07, 1.08242e-04, 8.68797e-04, 1.800537e-03,
            3.5435200e-02, 4.049301e-03, 9.94205e-04, 9.0599e-05,
            9.060e-06, 1.16348e-04, 1.766682e-03, 1.4358521e-02,
            -2.1372318e-02, -3.14188e-03, -3.39031e-04, -1.9550e-05,
        ], 6.681786379192989e-01, 7.653668647301797e-01),
        fila(0.857728610000272, [
            -4.77e-07, 1.08719e-04, 8.29220e-04, 1.399517e-03,
            3.5242081e-02, 4.215240e-03, 9.89437e-04, 8.7261e-05,
            8.106e-06, 9.3937e-05, 1.597881e-03, 1.3489246e-02,
            -2.2228718e-02, -3.306866e-03, -3.71456e-04, -2.1458e-05,
        ], 5.993769336819237e-01, 9.427934736519954e-01),
        fila(0.881921264348355, [
            -4.77e-07, 1.08719e-04, 7.8392e-04, 9.71317e-04,
            3.5007000e-02, 4.357815e-03, 9.80854e-04, 8.3923e-05,
            7.629e-06, 7.2956e-05, 1.432419e-03, 1.2627602e-02,
            -2.3074150e-02, -3.467083e-03, -4.04358e-04, -2.3365e-05,
        ], 5.345111359507916e-01, 1.111140466039205e+00),
        fila(0.903989293123443, [
            -9.54e-07, 1.08242e-04, 7.31945e-04, 5.15938e-04,
            3.4730434e-02, 4.477024e-03, 9.68933e-04, 8.0585e-05,
            6.676e-06, 5.2929e-05, 1.269817e-03, 1.1775017e-02,
            -2.3907185e-02, -3.622532e-03, -4.38213e-04, -2.5272e-05,
        ], 4.729647758913199e-01, 1.268786568327291e+00),
        fila(0.92387953251128675613, [
            -9.54e-07, 1.06812e-04, 6.74248e-04, 3.3379e-05,
            3.4412861e-02, 4.573822e-03, 9.54151e-04, 7.6771e-05,
            6.199e-06, 3.4332e-05, 1.111031e-03, 1.0933399e-02,
            -2.4725437e-02, -3.771782e-03, -4.72546e-04, -2.7657e-05,
        ], 4.1421356237309504879e-01, 1.414213562373095e+00),
        fila(0.941544065183021, [
            -9.54e-07, 1.05381e-04, 6.10352e-04, -4.75883e-04,
            3.4055710e-02, 4.649162e-03, 9.35555e-04, 7.3433e-05,
            5.245e-06, 1.7166e-05, 9.56535e-04, 1.0103703e-02,
            -2.5527000e-02, -3.914356e-03, -5.07355e-04, -3.0041e-05,
        ], 3.578057213145241e-01, 1.546020906725474e+00),
        fila(0.956940335732209, [
            -9.54e-07, 1.02520e-04, 5.39303e-04, -1.011848e-03,
            3.3659935e-02, 4.703045e-03, 9.15051e-04, 7.0095e-05,
            4.768e-06, 9.54e-07, 8.06808e-04, 9.287834e-03,
            -2.6310921e-02, -4.048824e-03, -5.42164e-04, -3.2425e-05,
        ], 3.033466836073424e-01, 1.662939224605090e+00),
        fila(0.970031253194544, [
            -1.431e-06, 9.9182e-05, 4.62532e-04, -1.573563e-03,
            3.3225536e-02, 4.737377e-03, 8.91685e-04, 6.6280e-05,
            4.292e-06, -1.3828e-05, 6.61850e-04, 8.487225e-03,
            -2.7073860e-02, -4.174709e-03, -5.76973e-04, -3.4809e-05,
        ], 2.504869601913055e-01, 1.763842528696710e+00),
        fila(0.98078528040323, [
            -1.431e-06, 9.5367e-05, 3.78609e-04, -2.161503e-03,
            3.2754898e-02, 4.752159e-03, 8.66413e-04, 6.2943e-05,
            3.815e-06, -2.718e-05, 5.22137e-04, 7.703304e-03,
            -2.7815342e-02, -4.290581e-03, -6.11782e-04, -3.7670e-05,
        ], 1.989123673796580e-01, 1.847759065022573e+00),
        fila(0.989176509964781, [
            -1.907e-06, 9.0122e-05, 2.88486e-04, -2.774239e-03,
            3.2248020e-02, 4.748821e-03, 8.38757e-04, 5.9605e-05,
            3.338e-06, -3.9577e-05, 3.88145e-04, 6.937027e-03,
            -2.8532982e-02, -4.395962e-03, -6.46591e-04, -4.0531e-05,
        ], 1.483359875383474e-01, 1.913880671464418e+00),
        fila(0.995184726672197, [
            -1.907e-06, 8.4400e-05, 1.91689e-04, -3.411293e-03,
            3.1706810e-02, 4.728317e-03, 8.09669e-04, 5.579e-05,
            3.338e-06, -5.0545e-05, 2.59876e-04, 6.189346e-03,
            -2.9224873e-02, -4.489899e-03, -6.80923e-04, -4.3392e-05,
        ], 9.849140335716425e-02, 1.961570560806461e+00),
        fila(0.998795456205172, [
            -2.384e-06, 7.7724e-05, 8.8215e-05, -4.072189e-03,
            3.1132698e-02, 4.691124e-03, 7.79152e-04, 5.2929e-05,
            2.861e-06, -6.0558e-05, 1.37329e-04, 5.462170e-03,
            -2.9890060e-02, -4.570484e-03, -7.14302e-04, -4.6253e-05,
        ], 4.912684976946725e-02, 1.990369453344394e+00),
    ];
    let fin: [f64; 15] = [
        3.5780907e-02, 1.7876148e-02, 3.134727e-03, 2.457142e-03,
        9.71317e-04, 2.18868e-04, 1.01566e-04, 1.3828e-05,
        3.0526638e-02, 4.638195e-03, 7.47204e-04, 4.9591e-05,
        4.756451e-03, 2.1458e-05, -6.9618e-05,
    ];
    let mut r = [0.0; 285];
    let mut i = 0;
    while i < 270 {
        r[i] = filas[i / 18][i % 18];
        i += 1;
    }
    i = 0;
    while i < 15 {
        let v = if i < 8 { fin[i] * SQRT2 * 0.5 } else { fin[i] };
        r[270+i] = (v / 2.384e-06) as FLOAT;
        i += 1;
    }
    r
};

const fn ventana(v: [f64; NL]) -> [FLOAT; NL] {
    let mut r = [0.0; NL];
    let mut i = 0;
    while i < NL {
        r[i] = v[i] as FLOAT;
        i += 1;
    }
    r
}

const win: [[FLOAT; NL]; 4] = [
    ventana([
        2.382191739347913e-13, 6.423305872147834e-13, 9.400849094049688e-13,
        1.122435026096556e-12, 1.183840321267481e-12, 1.122435026096556e-12,
        9.400849094049690e-13, 6.423305872147839e-13, 2.382191739347918e-13,
        5.456116108943412e-12, 4.878985199565852e-12, 4.240448995017367e-12,
        3.559909094758252e-12, 2.858043359288075e-12, 2.156177623817898e-12,
        1.475637723558783e-12, 8.371015190102974e-13, 2.599706096327376e-13,
        -5.456116108943412e-12, -4.878985199565852e-12, -4.240448995017367e-12,
        -3.559909094758252e-12, -2.858043359288076e-12, -2.156177623817898e-12,
        -1.475637723558783e-12, -8.371015190102975e-13, -2.599706096327376e-13,
        -2.382191739347923e-13, -6.423305872147843e-13, -9.400849094049696e-13,
        -1.122435026096556e-12, -1.183840321267481e-12, -1.122435026096556e-12,
        -9.400849094049694e-13, -6.423305872147840e-13, -2.382191739347918e-13,
    ]),
    ventana([
        2.382191739347913e-13, 6.423305872147834e-13, 9.400849094049688e-13,
        1.122435026096556e-12, 1.183840321267481e-12, 1.122435026096556e-12,
        9.400849094049688e-13, 6.423305872147841e-13, 2.382191739347918e-13,
        5.456116108943413e-12, 4.878985199565852e-12, 4.240448995017367e-12,
        3.559909094758253e-12, 2.858043359288075e-12, 2.156177623817898e-12,
        1.475637723558782e-12, 8.371015190102975e-13, 2.599706096327376e-13,
        -5.461314069809755e-12, -4.921085770524055e-12, -4.343405037091838e-12,
        -3.732668368707687e-12, -3.093523840190885e-12, -2.430835727329465e-12,
        -1.734679010007751e-12, -9.748253656609281e-13, -2.797435120168326e-13,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        -2.283748241799531e-13, -4.037858874020686e-13, -2.146547464825323e-13,
    ]),
    ventana([
        1.316524975873958e-01, 4.142135623730950e-01, 7.673269879789602e-01,
        1.091308501069271e+00, 1.303225372841206e+00, 1.569685577117490e+00,
        1.920982126971166e+00, 2.414213562373094e+00, 3.171594802363212e+00,
        4.510708503662055e+00, 7.595754112725146e+00, 2.290376554843115e+01,
        0.98480775301220802032, 0.64278760968653936292, 0.34202014332566882393,
        0.93969262078590842791, -0.17364817766693030343, -0.76604444311897790243,
        0.86602540378443870761, 0.500000000000000e+00,
        -5.144957554275265e-01, -4.717319685649723e-01, -3.133774542039019e-01,
        -1.819131996109812e-01, -9.457419252642064e-02, -4.096558288530405e-02,
        -1.419856857247115e-02, -3.699974673760037e-03,
        8.574929257125442e-01, 8.817419973177052e-01, 9.496286491027329e-01,
        9.833145924917901e-01, 9.955178160675857e-01, 9.991605581781475e-01,
        9.998991952444470e-01, 9.999931550702802e-01,
    ]),
    ventana([
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        2.283748241799531e-13, 4.037858874020686e-13, 2.146547464825323e-13,
        5.461314069809755e-12, 4.921085770524055e-12, 4.343405037091838e-12,
        3.732668368707687e-12, 3.093523840190885e-12, 2.430835727329466e-12,
        1.734679010007751e-12, 9.748253656609281e-13, 2.797435120168326e-13,
        -5.456116108943413e-12, -4.878985199565852e-12, -4.240448995017367e-12,
        -3.559909094758253e-12, -2.858043359288075e-12, -2.156177623817898e-12,
        -1.475637723558782e-12, -8.371015190102975e-13, -2.599706096327376e-13,
        -2.382191739347913e-13, -6.423305872147834e-13, -9.400849094049688e-13,
        -1.122435026096556e-12, -1.183840321267481e-12, -1.122435026096556e-12,
        -9.400849094049688e-13, -6.423305872147841e-13, -2.382191739347918e-13,
    ]),
];

const order: [usize; SBLIMIT] = [
    0, 1, 16, 17, 8, 9, 24, 25, 4, 5, 20, 21, 12, 13, 28, 29,
    2, 3, 18, 19, 10, 11, 26, 27, 6, 7, 22, 23, 14, 15, 30, 31,
];

// Ventana solapada sobre muestras PCM e IDCT de Takehiro Tominaga.
#[inline]
pub fn window_subband(x: &[sample_t], mut x1: usize, a: &mut [FLOAT]) -> Result<(), lame_errorcodes_t> {
    if x1 < 286 || x1 >= x.len().saturating_sub(224) || a.len() < SBLIMIT {
        return Err(LAME_INTERNALERROR);
    }
    let mut x2 = x1 - (286 + 14 - 238);
    let mut wp = 10;
    for i in 0..15 {
        let mut s = x[x2-224] * enwindow[wp-10];
        let mut t = x[x1+224] * enwindow[wp-10];
        for j in 1..8 {
            let w = enwindow[wp-10+j];
            s += x[x2-224+64*j] * w;
            t += x[x1+224-64*j] * w;
        }
        for j in 0..8 {
            let w = enwindow[wp-2+j];
            s += x[x1-256+64*j] * w;
            t -= x[x2+256-64*j] * w;
        }
        s *= enwindow[wp+6];
        let w = t - s;
        a[2*i] = t + s;
        a[2*i+1] = enwindow[wp+7] * w;
        wp += 18;
        x1 -= 1;
        x2 += 1;
    }
    let mut t = x[x1-16] * enwindow[wp-10];
    let mut s = x[x1-32] * enwindow[wp-2];
    t += (x[x1-48] - x[x1+16]) * enwindow[wp-9];
    s += x[x1-96] * enwindow[wp-1];
    t += (x[x1-80] + x[x1+48]) * enwindow[wp-8];
    s += x[x1-160] * enwindow[wp];
    t += (x[x1-112] - x[x1+80]) * enwindow[wp-7];
    s += x[x1-224] * enwindow[wp+1];
    t += (x[x1-144] + x[x1+112]) * enwindow[wp-6];
    s -= x[x1+32] * enwindow[wp+2];
    t += (x[x1-176] - x[x1+144]) * enwindow[wp-5];
    s -= x[x1+96] * enwindow[wp+3];
    t += (x[x1-208] + x[x1+176]) * enwindow[wp-4];
    s -= x[x1+160] * enwindow[wp+4];
    t += (x[x1-240] - x[x1+208]) * enwindow[wp-3];
    s -= x[x1+224];

    let u = s - t;
    let v = s + t;
    t = a[14];
    s = a[15] - t;
    a[31] = v + t;
    a[30] = u + s;
    a[15] = u - s;
    a[14] = v - t;

    let factor = |n: usize| enwindow[wp - n*18 + 7];
    for (i, j, n) in [(0,28,2), (1,29,2), (2,26,4), (3,27,4), (4,24,6), (5,25,6)] {
        let xr = a[j] - a[i];
        a[i] += a[j];
        a[j] = xr * factor(n);
    }
    let xr = a[22] - a[6];
    a[6] += a[22];
    a[22] = (xr as f64 * SQRT2) as FLOAT;
    let xr = a[23] - a[7];
    a[7] += a[23];
    a[23] = (xr as f64 * SQRT2 - a[7] as f64) as FLOAT;
    a[7] -= a[6];
    a[22] -= a[7];
    a[23] -= a[22];

    for (i, j) in [(6,31), (7,30), (22,15), (23,14)] {
        let xr = a[i];
        a[i] = a[j] - xr;
        a[j] += xr;
    }
    for (i, j, n) in [(8,20,10), (9,21,10), (10,18,12), (11,19,12), (12,16,14), (13,17,14)] {
        let xr = a[j] - a[i];
        a[i] += a[j];
        a[j] = xr * factor(n);
    }
    for (i, j) in [(20,24), (21,25)] {
        let xr = -a[i] + a[j];
        a[i] += a[j];
        a[j] = xr * factor(12);
    }
    for (i, j, n) in [(4,8,12), (5,9,12), (0,12,4), (1,13,4), (16,28,4)] {
        let xr = a[i] - a[j];
        a[i] += a[j];
        a[j] = xr * factor(n);
    }
    let xr = -a[17] + a[29];
    a[17] += a[29];
    a[29] = xr * factor(4);

    for (i, j) in [(2,10), (3,11)] {
        let xr = (SQRT2 * (a[i] - a[j]) as f64) as FLOAT;
        a[i] += a[j];
        a[j] = xr;
    }
    for (i, j) in [(18,26), (19,27)] {
        let xr = (SQRT2 * (-a[i] + a[j]) as f64) as FLOAT;
        a[i] += a[j];
        a[j] = xr - a[i];
    }
    let xr = a[2];
    a[19] -= a[3];
    a[3] -= xr;
    a[2] = a[31] - xr;
    a[31] += xr;
    let xr = a[3];
    a[11] -= a[19];
    a[18] -= xr;
    a[3] = a[30] - xr;
    a[30] += xr;
    let xr = a[18];
    a[27] -= a[11];
    a[19] -= xr;
    a[18] = a[15] - xr;
    a[15] += xr;
    for (i, j, k) in [(19,14,10), (10,23,11), (11,22,26), (26,7,27)] {
        let xr = a[i];
        a[k] -= xr;
        a[i] = a[j] - xr;
        a[j] += xr;
    }
    let xr = a[27];
    a[27] = a[6] - xr;
    a[6] += xr;
    for (i, j) in [(0,4), (1,5), (16,20), (17,21)] {
        let xr = (SQRT2 * (a[i] - a[j]) as f64) as FLOAT;
        a[i] += a[j];
        a[j] = xr;
    }
    for (i, j) in [(8,12), (9,13), (25,29)] {
        let xr = (-SQRT2 * (a[i] - a[j]) as f64) as FLOAT;
        a[i] += a[j];
        a[j] = xr - a[i];
    }
    let xr = (-SQRT2 * (a[24] + a[28]) as f64) as FLOAT;
    a[24] -= a[28];
    a[28] = xr - a[24];

    for cadena in [&[16,24,20,28][..], &[17,25,21,29], &[1,17,9,25,5,21,13,29], &order[..16]] {
        let mut xr = a[cadena[0]];
        for &i in &cadena[1..] {
            xr = a[i] - xr;
            a[i] = xr;
        }
    }
    for &i in &order[..16] {
        let xr = a[i];
        a[i] += a[31-i];
        a[31-i] -= xr;
    }
    Ok(())
}

// Tres transformadas cortas con los resultados intercalados.
#[inline]
pub fn mdct_short(inout: &mut [FLOAT]) -> Result<(), lame_errorcodes_t> {
    if inout.len() < 18 { return Err(LAME_INTERNALERROR); }
    let w = &win[SHORT_TYPE as usize];
    for l in 0..3 {
        let x = &mut inout[l..];
        let ts0 = x[6] * w[0] - x[15];
        let tc0 = x[0] * w[2] - x[9];
        let tc1 = ts0 + tc0;
        let tc2 = ts0 - tc0;
        let ts0 = x[15] * w[0] + x[6];
        let tc0 = x[9] * w[2] + x[0];
        let ts1 = ts0 + tc0;
        let ts2 = -ts0 + tc0;
        let tc0 = ((x[3] * w[1] - x[12]) as f64 * 2.069978111953089e-11) as FLOAT;
        let ts0 = ((x[12] * w[1] + x[3]) as f64 * 2.069978111953089e-11) as FLOAT;
        x[0] = (tc1 as f64 * 1.907525191737280e-11 + tc0 as f64) as FLOAT;
        x[15] = (-ts1 as f64 * 1.907525191737280e-11 + ts0 as f64) as FLOAT;
        let tc2 = (tc2 as f64 * 0.86602540378443870761 * 1.907525191737281e-11) as FLOAT;
        let ts1 = (ts1 as f64 * 0.5 * 1.907525191737281e-11 + ts0 as f64) as FLOAT;
        x[3] = tc2 - ts1;
        x[6] = tc2 + ts1;
        let tc1 = (tc1 as f64 * 0.5 * 1.907525191737281e-11 - tc0 as f64) as FLOAT;
        let ts2 = (ts2 as f64 * 0.86602540378443870761 * 1.907525191737281e-11) as FLOAT;
        x[9] = tc1 + ts2;
        x[12] = tc1 - ts2;
    }
    Ok(())
}

#[inline]
pub fn mdct_long(out: &mut [FLOAT], input: &[FLOAT]) -> Result<(), lame_errorcodes_t> {
    if out.len() < 18 || input.len() < 18 { return Err(LAME_INTERNALERROR); }
    let cx = &win[SHORT_TYPE as usize][12..];
    let tc1 = input[17] - input[9];
    let tc3 = input[15] - input[11];
    let tc4 = input[14] - input[12];
    let ts5 = input[0] + input[8];
    let ts6 = input[1] + input[7];
    let ts7 = input[2] + input[6];
    let ts8 = input[3] + input[5];

    out[17] = (ts5 + ts7 - ts8) - (ts6 - input[4]);
    let st = (ts5 + ts7 - ts8) * cx[7] + (ts6 - input[4]);
    let ct = (tc1 - tc3 - tc4) * cx[6];
    out[5] = ct + st;
    out[6] = ct - st;

    let tc2 = (input[16] - input[10]) * cx[6];
    let ts6 = ts6 * cx[7] + input[4];
    let ct = tc1 * cx[0] + tc2 + tc3 * cx[1] + tc4 * cx[2];
    let st = -ts5 * cx[4] + ts6 - ts7 * cx[5] + ts8 * cx[3];
    out[1] = ct + st;
    out[2] = ct - st;

    let ct = tc1 * cx[1] - tc2 - tc3 * cx[2] + tc4 * cx[0];
    let st = -ts5 * cx[5] + ts6 - ts7 * cx[3] + ts8 * cx[4];
    out[9] = ct + st;
    out[10] = ct - st;

    let ct = tc1 * cx[2] - tc2 + tc3 * cx[0] - tc4 * cx[1];
    let st = ts5 * cx[3] - ts6 + ts7 * cx[4] - ts8 * cx[5];
    out[13] = ct + st;
    out[14] = ct - st;

    let ts1 = input[8] - input[0];
    let ts3 = input[6] - input[2];
    let ts4 = input[5] - input[3];
    let tc5 = input[17] + input[9];
    let tc6 = input[16] + input[10];
    let tc7 = input[15] + input[11];
    let tc8 = input[14] + input[12];

    out[0] = (tc5 + tc7 + tc8) + (tc6 + input[13]);
    let ct = (tc5 + tc7 + tc8) * cx[7] - (tc6 + input[13]);
    let st = (ts1 - ts3 + ts4) * cx[6];
    out[11] = ct + st;
    out[12] = ct - st;

    let ts2 = (input[7] - input[1]) * cx[6];
    let tc6 = input[13] - tc6 * cx[7];
    let ct = tc5 * cx[3] - tc6 + tc7 * cx[4] + tc8 * cx[5];
    let st = ts1 * cx[2] + ts2 + ts3 * cx[0] + ts4 * cx[1];
    out[3] = ct + st;
    out[4] = ct - st;

    let ct = -tc5 * cx[5] + tc6 - tc7 * cx[3] - tc8 * cx[4];
    let st = ts1 * cx[1] + ts2 - ts3 * cx[2] - ts4 * cx[0];
    out[7] = ct + st;
    out[8] = ct - st;

    let ct = -tc5 * cx[4] + tc6 - tc7 * cx[5] - tc8 * cx[3];
    let st = ts1 * cx[0] - ts2 + ts3 * cx[1] - ts4 * cx[2];
    out[15] = ct + st;
    out[16] = ct - st;
    Ok(())
}

pub fn mdct_sub48(gfc: &mut lame_internal_flags, w0: &[sample_t], w1: &[sample_t])
    -> Result<(), lame_errorcodes_t>
{
    let cfg = &gfc.cfg;
    let esv = &mut gfc.sv_enc;
    let short = &win[SHORT_TYPE as usize];
    let tantab_l = &short[3..];
    let ca = &short[20..];
    let cs = &short[28..];
    if cfg.channels_out > 2 || cfg.mode_gr > 2 { return Err(LAME_INTERNALERROR); }
    for ch in 0..cfg.channels_out {
        let ch = ch as usize;
        let data = if ch == 0 { w0 } else { w1 };
        let mut wk = 286;
        for gr in 0..cfg.mode_gr {
            let gr = gr as usize;
            let gi = &mut gfc.l3_side.tt[gr][ch];
            let samp = &mut esv.sb_sample[ch][1-gr];
            for k in 0..9 {
                window_subband(data, wk, &mut samp[2*k])?;
                window_subband(data, wk+32, &mut samp[2*k+1])?;
                wk += 64;
                // Compensar la inversión del filtro de análisis.
                for band in (1..32).step_by(2) {
                    samp[2*k+1][band] *= -1.0;
                }
            }

            let [primero, segundo] = &mut esv.sb_sample[ch];
            let (band0, band1) = if gr == 0 { (primero, segundo) } else { (segundo, primero) };
            for band in 0..32 {
                let tipo = if gi.mixed_block_flag != 0 && band < 2 { 0 } else { gi.block_type };
                let col = order[band];
                let base = band * 18;
                let mdct_enc = &mut gi.xr[base..base+18];
                let amp = esv.amp_filter[band];
                if (amp as f64) < 1e-12 {
                    mdct_enc.fill(0.0);
                } else {
                    if (amp as f64) < 1.0 {
                        for k in 0..18 { band1[k][col] *= amp; }
                    }
                    if tipo == SHORT_TYPE {
                        // j = k + 3 en el bucle original.
                        for j in 0..NS/4 {
                            let w = short[j];
                            mdct_enc[j*3] = band0[6+j][col] * w - band0[11-j][col];
                            mdct_enc[j*3+9] = band0[17-j][col] * w + band0[12+j][col];
                            mdct_enc[j*3+1] = band0[12+j][col] * w - band0[17-j][col];
                            mdct_enc[j*3+10] = band1[5-j][col] * w + band1[j][col];
                            mdct_enc[j*3+2] = band1[j][col] * w - band1[5-j][col];
                            mdct_enc[j*3+11] = band1[11-j][col] * w + band1[6+j][col];
                        }
                        mdct_short(mdct_enc)?;
                    } else {
                        let w = win.get(tipo as usize).ok_or(LAME_INTERNALERROR)?;
                        let mut work = [0.0; 18];
                        // j = k + 9 en el bucle original.
                        for j in 0..NL/4 {
                            let a = w[j+18] * band1[j][col] + w[j+27] * band1[17-j][col];
                            let b = w[j] * band0[j][col] - w[j+9] * band0[17-j][col];
                            work[j] = a - b * tantab_l[j];
                            work[j+9] = a * tantab_l[j] + b;
                        }
                        mdct_long(mdct_enc, &work)?;
                    }
                }
                // La mariposa cruza la frontera con la banda anterior.
                if tipo != SHORT_TYPE && band != 0 {
                    for k in (0..8).rev() {
                        let bu = gi.xr[base+k] * ca[k] + gi.xr[base-1-k] * cs[k];
                        let bd = gi.xr[base+k] * cs[k] - gi.xr[base-1-k] * ca[k];
                        gi.xr[base-1-k] = bu;
                        gi.xr[base+k] = bd;
                    }
                }
            }
        }
        if cfg.mode_gr == 1 {
            esv.sb_sample[ch][0] = esv.sb_sample[ch][1];
        }
    }
    Ok(())
}
