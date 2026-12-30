// SPDX-License-Identifier: GPL-3.0-or-later
// Generado por genera_c.py a partir de dwsys/NUMfft_core.h de Praat (FFTPACK, de Paul N. Swarztrauber; en C por Monty, de Ogg Vorbis;
// adaptado por David Weenink). No se edita a mano.
modulo! {
pub unsafe fn drfti1(mut n: i64, mut wa: *mut f64, mut ifac: *mut i64) {
	let mut ntryh: [i64; 4] = [4, 2, 3, 5];
	let mut tpi: f64 = 0.0;
	let mut ntry: i64 = 0;
	let mut j: i64 = 0;
	let mut nl: i64 = 0;
	let mut nf: i64 = 0;
	let mut nq: i64 = 0;
	let mut nr: i64 = 0;
	let mut i: i64 = 0;
	let mut ib: i64 = 0;
	let mut argh: f64 = 0.0;
	let mut is: i64 = 0;
	let mut nfm1: i64 = 0;
	let mut l1: i64 = 0;
	let mut k1: i64 = 0;
	let mut ip: i64 = 0;
	let mut ld: i64 = 0;
	let mut l2: i64 = 0;
	let mut ido: i64 = 0;
	let mut ipm: i64 = 0;
	let mut argld: f64 = 0.0;
	let mut fi: f64 = 0.0;
	let mut ii: i64 = 0;
	let mut arg: f64 = 0.0;
	let mut pc = 0;
	loop {
		match pc {
			0 => {
				tpi = 6.28318530717958647692528676655900577_f64;
				ntry = 0;
				j = -1;
				nl = n;
				nf = 0;
				pc = 1; continue;
			}
			1 => {
				j += 1;
				if (j < 4) {
					ntry = (*(&raw mut ntryh as *mut i64).offset(((j)) as isize));
				} else {
					ntry += 2;
				}
				pc = 2; continue;
			}
			2 => {
				nq = (nl / ntry);
				nr = (nl - (ntry * nq));
				pc = if (nr != 0) { 3 } else { 4 }; continue;
			}
			3 => {
				pc = 1; continue;
			}
			4 => {
				pc = 5; continue;
			}
			5 => {
				nf += 1;
				*ifac.offset((((nf + 1))) as isize) = ntry;
				nl = nq;
				pc = if (ntry != 2) { 7 } else { 8 }; continue;
			}
			6 => {
				pc = 5; continue;
			}
			7 => {
				pc = 10; continue;
			}
			8 => {
				pc = 9; continue;
			}
			9 => {
				pc = if (nf == 1) { 12 } else { 13 }; continue;
			}
			10 => {
				pc = if (nl != 1) { 16 } else { 17 }; continue;
			}
			11 => {
				pc = 9; continue;
			}
			12 => {
				pc = 10; continue;
			}
			13 => {
				pc = 14; continue;
			}
			14 => {
				i = 1;
				while (i < nf) {
					ib = ((nf - i) + 1);
					*ifac.offset((((ib + 1))) as isize) = (*ifac.offset(((ib)) as isize));
					i += 1;
				}
				*ifac.offset(((2)) as isize) = 2;
				pc = 10; continue;
			}
			15 => {
				pc = 14; continue;
			}
			16 => {
				pc = 2; continue;
			}
			17 => {
				pc = 18; continue;
			}
			18 => {
				*ifac.offset(((0)) as isize) = n;
				*ifac.offset(((1)) as isize) = nf;
				argh = (tpi / ((n) as f64));
				is = 0;
				nfm1 = (nf - 1);
				l1 = 1;
				if (nfm1 == 0) {
					return ;
				}
				k1 = 0;
				while (k1 < nfm1) {
					ip = (*ifac.offset((((k1 + 2))) as isize));
					ld = 0;
					l2 = (l1 * ip);
					ido = (n / l2);
					ipm = (ip - 1);
					j = 0;
					while (j < ipm) {
						ld += l1;
						i = is;
						argld = (((ld) as f64) * argh);
						fi = 0.0_f64;
						ii = 2;
						while (ii < ido) {
							fi += 1.0_f64;
							arg = (fi * argld);
							*wa.offset((({ let t_ = i; i += 1; t_ })) as isize) = cos(arg);
							*wa.offset((({ let t_ = i; i += 1; t_ })) as isize) = sin(arg);
							ii += 2;
						}
						is += ido;
						j += 1;
					}
					l1 = l2;
					k1 += 1;
				}
				return ;
			}
			_ => {
				pc = 18; continue;
			}
		}
	}
}
pub unsafe fn NUMrffti(mut n: i64, mut wsave: *mut f64, mut ifac: *mut i64) {
	if (n == 1) {
		return ;
	}
	drfti1(n, wsave.offset(((n)) as isize), ifac);
}
pub unsafe fn dradf2(mut ido: i64, mut l1: i64, mut cc: *mut f64, mut ch: *mut f64, mut wa1: *mut f64) {
	let mut t1: i64 = 0;
	let mut t2: i64 = 0;
	let mut t0: i64 = 0;
	let mut t3: i64 = 0;
	let mut k: i64 = 0;
	let mut t4: i64 = 0;
	let mut t5: i64 = 0;
	let mut t6: i64 = 0;
	let mut i: i64 = 0;
	let mut tr2: f64 = 0.0;
	let mut ti2: f64 = 0.0;
	let mut pc = 0;
	loop {
		match pc {
			0 => {
				t1 = 0;
				t0 = { t2 = (l1 * ido); t2 };
				t3 = (ido << 1);
				k = 0;
				while (k < l1) {
					*ch.offset((((t1 << 1))) as isize) = ((*cc.offset(((t1)) as isize)) + (*cc.offset(((t2)) as isize)));
					*ch.offset((((((t1 << 1) + t3) - 1))) as isize) = ((*cc.offset(((t1)) as isize)) - (*cc.offset(((t2)) as isize)));
					t1 += ido;
					t2 += ido;
					k += 1;
				}
				if (ido < 2) {
					return ;
				}
				pc = if (ido == 2) { 1 } else { 2 }; continue;
			}
			1 => {
				pc = 4; continue;
			}
			2 => {
				pc = 3; continue;
			}
			3 => {
				t1 = 0;
				t2 = t0;
				k = 0;
				while (k < l1) {
					t3 = t2;
					t4 = ((t1 << 1) + (ido << 1));
					t5 = t1;
					t6 = (t1 + t1);
					i = 2;
					while (i < ido) {
						t3 += 2;
						t4 -= 2;
						t5 += 2;
						t6 += 2;
						tr2 = fma(((*wa1.offset((((i - 2))) as isize))), (*cc.offset((((t3 - 1))) as isize)), (((*wa1.offset((((i - 1))) as isize)) * (*cc.offset(((t3)) as isize)))));
						ti2 = fma(((*wa1.offset((((i - 2))) as isize))), (*cc.offset(((t3)) as isize)), -(((*wa1.offset((((i - 1))) as isize)) * (*cc.offset((((t3 - 1))) as isize)))));
						*ch.offset(((t6)) as isize) = ((*cc.offset(((t5)) as isize)) + ti2);
						*ch.offset(((t4)) as isize) = (ti2 - (*cc.offset(((t5)) as isize)));
						*ch.offset((((t6 - 1))) as isize) = ((*cc.offset((((t5 - 1))) as isize)) + tr2);
						*ch.offset((((t4 - 1))) as isize) = ((*cc.offset((((t5 - 1))) as isize)) - tr2);
						i += 2;
					}
					t1 += ido;
					t2 += ido;
					k += 1;
				}
				if ((ido % 2) == 1) {
					return ;
				}
				pc = 4; continue;
			}
			4 => {
				t3 = { t2 = ({ t1 = ido; t1 } - 1); t2 };
				t2 += t0;
				k = 0;
				while (k < l1) {
					*ch.offset(((t1)) as isize) = (-((*cc.offset(((t2)) as isize))));
					*ch.offset((((t1 - 1))) as isize) = (*cc.offset(((t3)) as isize));
					t1 += (ido << 1);
					t2 += ido;
					t3 += ido;
					k += 1;
				}
				return ;
			}
			_ => {
				pc = 3; continue;
			}
		}
	}
}
pub unsafe fn dradf4(mut ido: i64, mut l1: i64, mut cc: *mut f64, mut ch: *mut f64, mut wa1: *mut f64, mut wa2: *mut f64, mut wa3: *mut f64) {
	let mut hsqt2: f64 = 0.0;
	let mut t5: i64 = 0;
	let mut t6: i64 = 0;
	let mut t0: i64 = 0;
	let mut t1: i64 = 0;
	let mut t4: i64 = 0;
	let mut t2: i64 = 0;
	let mut t3: i64 = 0;
	let mut k: i64 = 0;
	let mut tr1: f64 = 0.0;
	let mut tr2: f64 = 0.0;
	let mut i: i64 = 0;
	let mut cr2: f64 = 0.0;
	let mut ci2: f64 = 0.0;
	let mut cr3: f64 = 0.0;
	let mut ci3: f64 = 0.0;
	let mut cr4: f64 = 0.0;
	let mut ci4: f64 = 0.0;
	let mut tr4: f64 = 0.0;
	let mut ti1: f64 = 0.0;
	let mut ti4: f64 = 0.0;
	let mut ti2: f64 = 0.0;
	let mut ti3: f64 = 0.0;
	let mut tr3: f64 = 0.0;
	let mut pc = 0;
	loop {
		match pc {
			0 => {
				hsqt2 = 0.70710678118654752440084436210485_f64;
				t0 = (l1 * ido);
				t1 = t0;
				t4 = (t1 << 1);
				t2 = (t1 + (t1 << 1));
				t3 = 0;
				k = 0;
				while (k < l1) {
					tr1 = ((*cc.offset(((t1)) as isize)) + (*cc.offset(((t2)) as isize)));
					tr2 = ((*cc.offset(((t3)) as isize)) + (*cc.offset(((t4)) as isize)));
					*ch.offset((({ t5 = (t3 << 2); t5 })) as isize) = (tr1 + tr2);
					*ch.offset((((((ido << 2) + t5) - 1))) as isize) = (tr2 - tr1);
					*ch.offset(((({ t5 += (ido << 1); t5 } - 1))) as isize) = ((*cc.offset(((t3)) as isize)) - (*cc.offset(((t4)) as isize)));
					*ch.offset(((t5)) as isize) = ((*cc.offset(((t2)) as isize)) - (*cc.offset(((t1)) as isize)));
					t1 += ido;
					t2 += ido;
					t3 += ido;
					t4 += ido;
					k += 1;
				}
				if (ido < 2) {
					return ;
				}
				pc = if (ido == 2) { 1 } else { 2 }; continue;
			}
			1 => {
				pc = 4; continue;
			}
			2 => {
				pc = 3; continue;
			}
			3 => {
				t1 = 0;
				k = 0;
				while (k < l1) {
					t2 = t1;
					t4 = (t1 << 2);
					t5 = ({ t6 = (ido << 1); t6 } + t4);
					i = 2;
					while (i < ido) {
						t3 = { t2 += 2; t2 };
						t4 += 2;
						t5 -= 2;
						t3 += t0;
						cr2 = fma(((*wa1.offset((((i - 2))) as isize))), (*cc.offset((((t3 - 1))) as isize)), (((*wa1.offset((((i - 1))) as isize)) * (*cc.offset(((t3)) as isize)))));
						ci2 = fma(((*wa1.offset((((i - 2))) as isize))), (*cc.offset(((t3)) as isize)), -(((*wa1.offset((((i - 1))) as isize)) * (*cc.offset((((t3 - 1))) as isize)))));
						t3 += t0;
						cr3 = fma(((*wa2.offset((((i - 2))) as isize))), (*cc.offset((((t3 - 1))) as isize)), (((*wa2.offset((((i - 1))) as isize)) * (*cc.offset(((t3)) as isize)))));
						ci3 = fma(((*wa2.offset((((i - 2))) as isize))), (*cc.offset(((t3)) as isize)), -(((*wa2.offset((((i - 1))) as isize)) * (*cc.offset((((t3 - 1))) as isize)))));
						t3 += t0;
						cr4 = fma(((*wa3.offset((((i - 2))) as isize))), (*cc.offset((((t3 - 1))) as isize)), (((*wa3.offset((((i - 1))) as isize)) * (*cc.offset(((t3)) as isize)))));
						ci4 = fma(((*wa3.offset((((i - 2))) as isize))), (*cc.offset(((t3)) as isize)), -(((*wa3.offset((((i - 1))) as isize)) * (*cc.offset((((t3 - 1))) as isize)))));
						tr1 = (cr2 + cr4);
						tr4 = (cr4 - cr2);
						ti1 = (ci2 + ci4);
						ti4 = (ci2 - ci4);
						ti2 = ((*cc.offset(((t2)) as isize)) + ci3);
						ti3 = ((*cc.offset(((t2)) as isize)) - ci3);
						tr2 = ((*cc.offset((((t2 - 1))) as isize)) + cr3);
						tr3 = ((*cc.offset((((t2 - 1))) as isize)) - cr3);
						*ch.offset((((t4 - 1))) as isize) = (tr1 + tr2);
						*ch.offset(((t4)) as isize) = (ti1 + ti2);
						*ch.offset((((t5 - 1))) as isize) = (tr3 - ti4);
						*ch.offset(((t5)) as isize) = (tr4 - ti3);
						*ch.offset(((((t4 + t6) - 1))) as isize) = (ti4 + tr3);
						*ch.offset((((t4 + t6))) as isize) = (tr4 + ti3);
						*ch.offset(((((t5 + t6) - 1))) as isize) = (tr2 - tr1);
						*ch.offset((((t5 + t6))) as isize) = (ti1 - ti2);
						i += 2;
					}
					t1 += ido;
					k += 1;
				}
				if ((ido % 2) == 1) {
					return ;
				}
				pc = 4; continue;
			}
			4 => {
				t2 = ({ t1 = ((t0 + ido) - 1); t1 } + (t0 << 1));
				t3 = (ido << 2);
				t4 = ido;
				t5 = (ido << 1);
				t6 = ido;
				k = 0;
				while (k < l1) {
					ti1 = ((-(hsqt2)) * ((*cc.offset(((t1)) as isize)) + (*cc.offset(((t2)) as isize))));
					tr1 = (hsqt2 * ((*cc.offset(((t1)) as isize)) - (*cc.offset(((t2)) as isize))));
					*ch.offset((((t4 - 1))) as isize) = (tr1 + (*cc.offset((((t6 - 1))) as isize)));
					*ch.offset(((((t4 + t5) - 1))) as isize) = ((*cc.offset((((t6 - 1))) as isize)) - tr1);
					*ch.offset(((t4)) as isize) = (ti1 - (*cc.offset((((t1 + t0))) as isize)));
					*ch.offset((((t4 + t5))) as isize) = (ti1 + (*cc.offset((((t1 + t0))) as isize)));
					t1 += ido;
					t2 += ido;
					t4 += t3;
					t6 += ido;
					k += 1;
				}
				return ;
			}
			_ => {
				pc = 3; continue;
			}
		}
	}
}
pub unsafe fn dradfg(mut ido: i64, mut ip: i64, mut l1: i64, mut idl1: i64, mut cc: *mut f64, mut c1: *mut f64, mut c2: *mut f64, mut ch: *mut f64, mut ch2: *mut f64, mut wa: *mut f64) {
	let mut tpi: f64 = 0.0;
	let mut is: i64 = 0;
	let mut t1: i64 = 0;
	let mut t2: i64 = 0;
	let mut t3: i64 = 0;
	let mut t4: i64 = 0;
	let mut t5: i64 = 0;
	let mut t6: i64 = 0;
	let mut t7: i64 = 0;
	let mut t8: i64 = 0;
	let mut t9: i64 = 0;
	let mut arg: f64 = 0.0;
	let mut dcp: f64 = 0.0;
	let mut dsp: f64 = 0.0;
	let mut ipph: i64 = 0;
	let mut ipp2: i64 = 0;
	let mut idp2: i64 = 0;
	let mut nbd: i64 = 0;
	let mut t0: i64 = 0;
	let mut t10: i64 = 0;
	let mut ik: i64 = 0;
	let mut j: i64 = 0;
	let mut k: i64 = 0;
	let mut idij: i64 = 0;
	let mut i: i64 = 0;
	let mut ar1: f64 = 0.0;
	let mut ai1: f64 = 0.0;
	let mut l: i64 = 0;
	let mut ar1h: f64 = 0.0;
	let mut dc2: f64 = 0.0;
	let mut ds2: f64 = 0.0;
	let mut ar2: f64 = 0.0;
	let mut ai2: f64 = 0.0;
	let mut ar2h: f64 = 0.0;
	let mut ic: i64 = 0;
	let mut pc = 0;
	loop {
		match pc {
			0 => {
				tpi = 6.28318530717958647692528676655900577_f64;
				arg = (tpi / ((ip) as f64));
				dcp = cos(arg);
				dsp = sin(arg);
				ipph = ((ip + 1) >> 1);
				ipp2 = ip;
				idp2 = ido;
				nbd = ((ido - 1) >> 1);
				t0 = (l1 * ido);
				t10 = (ip * ido);
				pc = if (ido == 1) { 1 } else { 2 }; continue;
			}
			1 => {
				pc = 4; continue;
			}
			2 => {
				pc = 3; continue;
			}
			3 => {
				ik = 0;
				while (ik < idl1) {
					*ch2.offset(((ik)) as isize) = (*c2.offset(((ik)) as isize));
					ik += 1;
				}
				t1 = 0;
				j = 1;
				while (j < ip) {
					t1 += t0;
					t2 = t1;
					k = 0;
					while (k < l1) {
						*ch.offset(((t2)) as isize) = (*c1.offset(((t2)) as isize));
						t2 += ido;
						k += 1;
					}
					j += 1;
				}
				is = (-(ido));
				t1 = 0;
				if (nbd > l1) {
					j = 1;
					while (j < ip) {
						t1 += t0;
						is += ido;
						t2 = ((-(ido)) + t1);
						k = 0;
						while (k < l1) {
							idij = (is - 1);
							t2 += ido;
							t3 = t2;
							i = 2;
							while (i < ido) {
								idij += 2;
								t3 += 2;
								*ch.offset((((t3 - 1))) as isize) = fma(((*wa.offset((((idij - 1))) as isize))), (*c1.offset((((t3 - 1))) as isize)), (((*wa.offset(((idij)) as isize)) * (*c1.offset(((t3)) as isize)))));
								*ch.offset(((t3)) as isize) = fma(((*wa.offset((((idij - 1))) as isize))), (*c1.offset(((t3)) as isize)), -(((*wa.offset(((idij)) as isize)) * (*c1.offset((((t3 - 1))) as isize)))));
								i += 2;
							}
							k += 1;
						}
						j += 1;
					}
				} else {
					j = 1;
					while (j < ip) {
						is += ido;
						idij = (is - 1);
						t1 += t0;
						t2 = t1;
						i = 2;
						while (i < ido) {
							idij += 2;
							t2 += 2;
							t3 = t2;
							k = 0;
							while (k < l1) {
								*ch.offset((((t3 - 1))) as isize) = fma(((*wa.offset((((idij - 1))) as isize))), (*c1.offset((((t3 - 1))) as isize)), (((*wa.offset(((idij)) as isize)) * (*c1.offset(((t3)) as isize)))));
								*ch.offset(((t3)) as isize) = fma(((*wa.offset((((idij - 1))) as isize))), (*c1.offset(((t3)) as isize)), -(((*wa.offset(((idij)) as isize)) * (*c1.offset((((t3 - 1))) as isize)))));
								t3 += ido;
								k += 1;
							}
							i += 2;
						}
						j += 1;
					}
				}
				t1 = 0;
				t2 = (ipp2 * t0);
				if (nbd < l1) {
					j = 1;
					while (j < ipph) {
						t1 += t0;
						t2 -= t0;
						t3 = t1;
						t4 = t2;
						i = 2;
						while (i < ido) {
							t3 += 2;
							t4 += 2;
							t5 = (t3 - ido);
							t6 = (t4 - ido);
							k = 0;
							while (k < l1) {
								t5 += ido;
								t6 += ido;
								*c1.offset((((t5 - 1))) as isize) = ((*ch.offset((((t5 - 1))) as isize)) + (*ch.offset((((t6 - 1))) as isize)));
								*c1.offset((((t6 - 1))) as isize) = ((*ch.offset(((t5)) as isize)) - (*ch.offset(((t6)) as isize)));
								*c1.offset(((t5)) as isize) = ((*ch.offset(((t5)) as isize)) + (*ch.offset(((t6)) as isize)));
								*c1.offset(((t6)) as isize) = ((*ch.offset((((t6 - 1))) as isize)) - (*ch.offset((((t5 - 1))) as isize)));
								k += 1;
							}
							i += 2;
						}
						j += 1;
					}
				} else {
					j = 1;
					while (j < ipph) {
						t1 += t0;
						t2 -= t0;
						t3 = t1;
						t4 = t2;
						k = 0;
						while (k < l1) {
							t5 = t3;
							t6 = t4;
							i = 2;
							while (i < ido) {
								t5 += 2;
								t6 += 2;
								*c1.offset((((t5 - 1))) as isize) = ((*ch.offset((((t5 - 1))) as isize)) + (*ch.offset((((t6 - 1))) as isize)));
								*c1.offset((((t6 - 1))) as isize) = ((*ch.offset(((t5)) as isize)) - (*ch.offset(((t6)) as isize)));
								*c1.offset(((t5)) as isize) = ((*ch.offset(((t5)) as isize)) + (*ch.offset(((t6)) as isize)));
								*c1.offset(((t6)) as isize) = ((*ch.offset((((t6 - 1))) as isize)) - (*ch.offset((((t5 - 1))) as isize)));
								i += 2;
							}
							t3 += ido;
							t4 += ido;
							k += 1;
						}
						j += 1;
					}
				}
				pc = 4; continue;
			}
			4 => {
				ik = 0;
				while (ik < idl1) {
					*c2.offset(((ik)) as isize) = (*ch2.offset(((ik)) as isize));
					ik += 1;
				}
				t1 = 0;
				t2 = (ipp2 * idl1);
				j = 1;
				while (j < ipph) {
					t1 += t0;
					t2 -= t0;
					t3 = (t1 - ido);
					t4 = (t2 - ido);
					k = 0;
					while (k < l1) {
						t3 += ido;
						t4 += ido;
						*c1.offset(((t3)) as isize) = ((*ch.offset(((t3)) as isize)) + (*ch.offset(((t4)) as isize)));
						*c1.offset(((t4)) as isize) = ((*ch.offset(((t4)) as isize)) - (*ch.offset(((t3)) as isize)));
						k += 1;
					}
					j += 1;
				}
				ar1 = 1.0_f64;
				ai1 = 0.0_f64;
				t1 = 0;
				t2 = (ipp2 * idl1);
				t3 = ((ip - 1) * idl1);
				l = 1;
				while (l < ipph) {
					t1 += idl1;
					t2 -= idl1;
					ar1h = fma((dcp), ar1, -((dsp * ai1)));
					ai1 = fma((dcp), ai1, ((dsp * ar1)));
					ar1 = ar1h;
					t4 = t1;
					t5 = t2;
					t6 = t3;
					t7 = idl1;
					ik = 0;
					while (ik < idl1) {
						*ch2.offset((({ let t_ = t4; t4 += 1; t_ })) as isize) = fma((ar1), (*c2.offset((({ let t_ = t7; t7 += 1; t_ })) as isize)), (*c2.offset(((ik)) as isize)));
						*ch2.offset((({ let t_ = t5; t5 += 1; t_ })) as isize) = (ai1 * (*c2.offset((({ let t_ = t6; t6 += 1; t_ })) as isize)));
						ik += 1;
					}
					dc2 = ar1;
					ds2 = ai1;
					ar2 = ar1;
					ai2 = ai1;
					t4 = idl1;
					t5 = ((ipp2 - 1) * idl1);
					j = 2;
					while (j < ipph) {
						t4 += idl1;
						t5 -= idl1;
						ar2h = fma((dc2), ar2, -((ds2 * ai2)));
						ai2 = fma((dc2), ai2, ((ds2 * ar2)));
						ar2 = ar2h;
						t6 = t1;
						t7 = t2;
						t8 = t4;
						t9 = t5;
						ik = 0;
						while (ik < idl1) {
							{ let (x_, y_) = (ar2, (*c2.offset((({ let t_ = t8; t8 += 1; t_ })) as isize))); let p_ = &raw mut *ch2.offset((({ let t_ = t6; t6 += 1; t_ })) as isize); *p_ = fma(x_, y_, *p_) };
							{ let (x_, y_) = (ai2, (*c2.offset((({ let t_ = t9; t9 += 1; t_ })) as isize))); let p_ = &raw mut *ch2.offset((({ let t_ = t7; t7 += 1; t_ })) as isize); *p_ = fma(x_, y_, *p_) };
							ik += 1;
						}
						j += 1;
					}
					l += 1;
				}
				t1 = 0;
				j = 1;
				while (j < ipph) {
					t1 += idl1;
					t2 = t1;
					ik = 0;
					while (ik < idl1) {
						*ch2.offset(((ik)) as isize) += (*c2.offset((({ let t_ = t2; t2 += 1; t_ })) as isize));
						ik += 1;
					}
					j += 1;
				}
				pc = if (ido < l1) { 6 } else { 7 }; continue;
			}
			5 => {
				pc = 3; continue;
			}
			6 => {
				pc = 9; continue;
			}
			7 => {
				pc = 8; continue;
			}
			8 => {
				t1 = 0;
				t2 = 0;
				k = 0;
				while (k < l1) {
					t3 = t1;
					t4 = t2;
					i = 0;
					while (i < ido) {
						*cc.offset((({ let t_ = t4; t4 += 1; t_ })) as isize) = (*ch.offset((({ let t_ = t3; t3 += 1; t_ })) as isize));
						i += 1;
					}
					t1 += ido;
					t2 += t10;
					k += 1;
				}
				pc = 11; continue;
			}
			9 => {
				i = 0;
				while (i < ido) {
					t1 = i;
					t2 = i;
					k = 0;
					while (k < l1) {
						*cc.offset(((t2)) as isize) = (*ch.offset(((t1)) as isize));
						t1 += ido;
						t2 += t10;
						k += 1;
					}
					i += 1;
				}
				pc = 11; continue;
			}
			10 => {
				pc = 8; continue;
			}
			11 => {
				t1 = 0;
				t2 = (ido << 1);
				t3 = 0;
				t4 = (ipp2 * t0);
				j = 1;
				while (j < ipph) {
					t1 += t2;
					t3 += t0;
					t4 -= t0;
					t5 = t1;
					t6 = t3;
					t7 = t4;
					k = 0;
					while (k < l1) {
						*cc.offset((((t5 - 1))) as isize) = (*ch.offset(((t6)) as isize));
						*cc.offset(((t5)) as isize) = (*ch.offset(((t7)) as isize));
						t5 += t10;
						t6 += ido;
						t7 += ido;
						k += 1;
					}
					j += 1;
				}
				if (ido == 1) {
					return ;
				}
				pc = if (nbd < l1) { 13 } else { 14 }; continue;
			}
			12 => {
				pc = 9; continue;
			}
			13 => {
				pc = 16; continue;
			}
			14 => {
				pc = 15; continue;
			}
			15 => {
				t1 = (-(ido));
				t3 = 0;
				t4 = 0;
				t5 = (ipp2 * t0);
				j = 1;
				while (j < ipph) {
					t1 += t2;
					t3 += t2;
					t4 += t0;
					t5 -= t0;
					t6 = t1;
					t7 = t3;
					t8 = t4;
					t9 = t5;
					k = 0;
					while (k < l1) {
						i = 2;
						while (i < ido) {
							ic = (idp2 - i);
							*cc.offset(((((i + t7) - 1))) as isize) = ((*ch.offset(((((i + t8) - 1))) as isize)) + (*ch.offset(((((i + t9) - 1))) as isize)));
							*cc.offset(((((ic + t6) - 1))) as isize) = ((*ch.offset(((((i + t8) - 1))) as isize)) - (*ch.offset(((((i + t9) - 1))) as isize)));
							*cc.offset((((i + t7))) as isize) = ((*ch.offset((((i + t8))) as isize)) + (*ch.offset((((i + t9))) as isize)));
							*cc.offset((((ic + t6))) as isize) = ((*ch.offset((((i + t9))) as isize)) - (*ch.offset((((i + t8))) as isize)));
							i += 2;
						}
						t6 += t10;
						t7 += t10;
						t8 += ido;
						t9 += ido;
						k += 1;
					}
					j += 1;
				}
				return ;
				pc = 16; continue;
			}
			16 => {
				t1 = (-(ido));
				t3 = 0;
				t4 = 0;
				t5 = (ipp2 * t0);
				j = 1;
				while (j < ipph) {
					t1 += t2;
					t3 += t2;
					t4 += t0;
					t5 -= t0;
					i = 2;
					while (i < ido) {
						t6 = ((idp2 + t1) - i);
						t7 = (i + t3);
						t8 = (i + t4);
						t9 = (i + t5);
						k = 0;
						while (k < l1) {
							*cc.offset((((t7 - 1))) as isize) = ((*ch.offset((((t8 - 1))) as isize)) + (*ch.offset((((t9 - 1))) as isize)));
							*cc.offset((((t6 - 1))) as isize) = ((*ch.offset((((t8 - 1))) as isize)) - (*ch.offset((((t9 - 1))) as isize)));
							*cc.offset(((t7)) as isize) = ((*ch.offset(((t8)) as isize)) + (*ch.offset(((t9)) as isize)));
							*cc.offset(((t6)) as isize) = ((*ch.offset(((t9)) as isize)) - (*ch.offset(((t8)) as isize)));
							t6 += t10;
							t7 += t10;
							t8 += ido;
							t9 += ido;
							k += 1;
						}
						i += 2;
					}
					j += 1;
				}
				return ;
			}
			_ => {
				pc = 15; continue;
			}
		}
	}
}
pub unsafe fn drftf1(mut n: i64, mut c: *mut f64, mut ch: *mut f64, mut wa: *mut f64, mut ifac: *mut i64) {
	let mut nf: i64 = 0;
	let mut na: i64 = 0;
	let mut l2: i64 = 0;
	let mut iw: i64 = 0;
	let mut k1: i64 = 0;
	let mut kh: i64 = 0;
	let mut ip: i64 = 0;
	let mut l1: i64 = 0;
	let mut ido: i64 = 0;
	let mut idl1: i64 = 0;
	let mut ix2: i64 = 0;
	let mut ix3: i64 = 0;
	let mut i: i64 = 0;
	let mut pc = 0;
	loop {
		match pc {
			0 => {
				nf = (*ifac.offset(((1)) as isize));
				na = 1;
				l2 = n;
				iw = n;
				k1 = 0;
				pc = 1; continue;
			}
			1 => {
				pc = if (k1 < nf) { 2 } else { 4 }; continue;
			}
			2 => {
				kh = (nf - k1);
				ip = (*ifac.offset((((kh + 1))) as isize));
				l1 = (l2 / ip);
				ido = (n / l2);
				idl1 = (ido * l1);
				iw -= ((ip - 1) * ido);
				na = (1 - na);
				pc = if (ip != 4) { 5 } else { 6 }; continue;
			}
			3 => {
				k1 += 1;
				pc = 1; continue;
			}
			4 => {
				if (na == 1) {
					return ;
				}
				i = 0;
				while (i < n) {
					*c.offset(((i)) as isize) = (*ch.offset(((i)) as isize));
					i += 1;
				}
				return ;
			}
			5 => {
				pc = 8; continue;
			}
			6 => {
				pc = 7; continue;
			}
			7 => {
				ix2 = (iw + ido);
				ix3 = (ix2 + ido);
				if (na != 0) {
					dradf4(ido, l1, ch, c, wa.offset(((iw)) as isize).offset((-(1)) as isize), wa.offset(((ix2)) as isize).offset((-(1)) as isize), wa.offset(((ix3)) as isize).offset((-(1)) as isize));
				} else {
					dradf4(ido, l1, c, ch, wa.offset(((iw)) as isize).offset((-(1)) as isize), wa.offset(((ix2)) as isize).offset((-(1)) as isize), wa.offset(((ix3)) as isize).offset((-(1)) as isize));
				}
				pc = 10; continue;
			}
			8 => {
				pc = if (ip != 2) { 12 } else { 13 }; continue;
			}
			9 => {
				pc = 7; continue;
			}
			10 => {
				l2 = l1;
				pc = 3; continue;
			}
			11 => {
				pc = 8; continue;
			}
			12 => {
				pc = 15; continue;
			}
			13 => {
				pc = 14; continue;
			}
			14 => {
				pc = if (na != 0) { 17 } else { 18 }; continue;
			}
			15 => {
				if (ido == 1) {
					na = (1 - na);
				}
				pc = if (na != 0) { 24 } else { 25 }; continue;
			}
			16 => {
				pc = 14; continue;
			}
			17 => {
				pc = 20; continue;
			}
			18 => {
				pc = 19; continue;
			}
			19 => {
				dradf2(ido, l1, c, ch, wa.offset(((iw)) as isize).offset((-(1)) as isize));
				pc = 10; continue;
			}
			20 => {
				dradf2(ido, l1, ch, c, wa.offset(((iw)) as isize).offset((-(1)) as isize));
				pc = 10; continue;
			}
			21 => {
				pc = 19; continue;
			}
			22 => {
				pc = 20; continue;
			}
			23 => {
				pc = 15; continue;
			}
			24 => {
				pc = 27; continue;
			}
			25 => {
				pc = 26; continue;
			}
			26 => {
				dradfg(ido, ip, l1, idl1, c, c, c, ch, ch, wa.offset(((iw)) as isize).offset((-(1)) as isize));
				na = 1;
				pc = 10; continue;
			}
			27 => {
				dradfg(ido, ip, l1, idl1, ch, ch, ch, c, c, wa.offset(((iw)) as isize).offset((-(1)) as isize));
				na = 0;
				pc = 10; continue;
			}
			28 => {
				pc = 26; continue;
			}
			_ => {
				pc = 27; continue;
			}
		}
	}
}
pub unsafe fn dradb2(mut ido: i64, mut l1: i64, mut cc: *mut f64, mut ch: *mut f64, mut wa1: *mut f64) {
	let mut t0: i64 = 0;
	let mut t1: i64 = 0;
	let mut t2: i64 = 0;
	let mut t3: i64 = 0;
	let mut k: i64 = 0;
	let mut t4: i64 = 0;
	let mut t5: i64 = 0;
	let mut t6: i64 = 0;
	let mut i: i64 = 0;
	let mut tr2: f64 = 0.0;
	let mut ti2: f64 = 0.0;
	let mut pc = 0;
	loop {
		match pc {
			0 => {
				t0 = (l1 * ido);
				t1 = 0;
				t2 = 0;
				t3 = ((ido << 1) - 1);
				k = 0;
				while (k < l1) {
					*ch.offset(((t1)) as isize) = ((*cc.offset(((t2)) as isize)) + (*cc.offset((((t3 + t2))) as isize)));
					*ch.offset((((t1 + t0))) as isize) = ((*cc.offset(((t2)) as isize)) - (*cc.offset((((t3 + t2))) as isize)));
					t2 = ({ t1 += ido; t1 } << 1);
					k += 1;
				}
				if (ido < 2) {
					return ;
				}
				pc = if (ido == 2) { 1 } else { 2 }; continue;
			}
			1 => {
				pc = 4; continue;
			}
			2 => {
				pc = 3; continue;
			}
			3 => {
				t1 = 0;
				t2 = 0;
				k = 0;
				while (k < l1) {
					t3 = t1;
					t5 = ({ t4 = t2; t4 } + (ido << 1));
					t6 = (t0 + t1);
					i = 2;
					while (i < ido) {
						t3 += 2;
						t4 += 2;
						t5 -= 2;
						t6 += 2;
						*ch.offset((((t3 - 1))) as isize) = ((*cc.offset((((t4 - 1))) as isize)) + (*cc.offset((((t5 - 1))) as isize)));
						tr2 = ((*cc.offset((((t4 - 1))) as isize)) - (*cc.offset((((t5 - 1))) as isize)));
						*ch.offset(((t3)) as isize) = ((*cc.offset(((t4)) as isize)) - (*cc.offset(((t5)) as isize)));
						ti2 = ((*cc.offset(((t4)) as isize)) + (*cc.offset(((t5)) as isize)));
						*ch.offset((((t6 - 1))) as isize) = fma(((*wa1.offset((((i - 2))) as isize))), tr2, -(((*wa1.offset((((i - 1))) as isize)) * ti2)));
						*ch.offset(((t6)) as isize) = fma(((*wa1.offset((((i - 2))) as isize))), ti2, (((*wa1.offset((((i - 1))) as isize)) * tr2)));
						i += 2;
					}
					t2 = ({ t1 += ido; t1 } << 1);
					k += 1;
				}
				if ((ido % 2) == 1) {
					return ;
				}
				pc = 4; continue;
			}
			4 => {
				t1 = (ido - 1);
				t2 = (ido - 1);
				k = 0;
				while (k < l1) {
					*ch.offset(((t1)) as isize) = ((*cc.offset(((t2)) as isize)) + (*cc.offset(((t2)) as isize)));
					*ch.offset((((t1 + t0))) as isize) = (-(((*cc.offset((((t2 + 1))) as isize)) + (*cc.offset((((t2 + 1))) as isize)))));
					t1 += ido;
					t2 += (ido << 1);
					k += 1;
				}
				return ;
			}
			_ => {
				pc = 3; continue;
			}
		}
	}
}
pub unsafe fn dradb3(mut ido: i64, mut l1: i64, mut cc: *mut f64, mut ch: *mut f64, mut wa1: *mut f64, mut wa2: *mut f64) {
	let mut taur: f64 = 0.0;
	let mut taui: f64 = 0.0;
	let mut t0: i64 = 0;
	let mut t1: i64 = 0;
	let mut t2: i64 = 0;
	let mut t3: i64 = 0;
	let mut t4: i64 = 0;
	let mut t5: i64 = 0;
	let mut k: i64 = 0;
	let mut tr2: f64 = 0.0;
	let mut cr2: f64 = 0.0;
	let mut ci3: f64 = 0.0;
	let mut t7: i64 = 0;
	let mut t6: i64 = 0;
	let mut t8: i64 = 0;
	let mut t9: i64 = 0;
	let mut t10: i64 = 0;
	let mut i: i64 = 0;
	let mut ti2: f64 = 0.0;
	let mut ci2: f64 = 0.0;
	let mut cr3: f64 = 0.0;
	let mut dr2: f64 = 0.0;
	let mut dr3: f64 = 0.0;
	let mut di2: f64 = 0.0;
	let mut di3: f64 = 0.0;
	taur = (-(0.5_f64));
	taui = 0.86602540378443864676372317075293618_f64;
	t0 = (l1 * ido);
	t1 = 0;
	t2 = (t0 << 1);
	t3 = (ido << 1);
	t4 = (ido + (ido << 1));
	t5 = 0;
	k = 0;
	while (k < l1) {
		tr2 = ((*cc.offset((((t3 - 1))) as isize)) + (*cc.offset((((t3 - 1))) as isize)));
		cr2 = fma((taur), tr2, (*cc.offset(((t5)) as isize)));
		*ch.offset(((t1)) as isize) = ((*cc.offset(((t5)) as isize)) + tr2);
		ci3 = (taui * ((*cc.offset(((t3)) as isize)) + (*cc.offset(((t3)) as isize))));
		*ch.offset((((t1 + t0))) as isize) = (cr2 - ci3);
		*ch.offset((((t1 + t2))) as isize) = (cr2 + ci3);
		t1 += ido;
		t3 += t4;
		t5 += t4;
		k += 1;
	}
	if (ido == 1) {
		return ;
	}
	t1 = 0;
	t3 = (ido << 1);
	k = 0;
	while (k < l1) {
		t7 = (t1 + (t1 << 1));
		t6 = { t5 = (t7 + t3); t5 };
		t8 = t1;
		t10 = ({ t9 = (t1 + t0); t9 } + t0);
		i = 2;
		while (i < ido) {
			t5 += 2;
			t6 -= 2;
			t7 += 2;
			t8 += 2;
			t9 += 2;
			t10 += 2;
			tr2 = ((*cc.offset((((t5 - 1))) as isize)) + (*cc.offset((((t6 - 1))) as isize)));
			cr2 = fma((taur), tr2, (*cc.offset((((t7 - 1))) as isize)));
			*ch.offset((((t8 - 1))) as isize) = ((*cc.offset((((t7 - 1))) as isize)) + tr2);
			ti2 = ((*cc.offset(((t5)) as isize)) - (*cc.offset(((t6)) as isize)));
			ci2 = fma((taur), ti2, (*cc.offset(((t7)) as isize)));
			*ch.offset(((t8)) as isize) = ((*cc.offset(((t7)) as isize)) + ti2);
			cr3 = (taui * ((*cc.offset((((t5 - 1))) as isize)) - (*cc.offset((((t6 - 1))) as isize))));
			ci3 = (taui * ((*cc.offset(((t5)) as isize)) + (*cc.offset(((t6)) as isize))));
			dr2 = (cr2 - ci3);
			dr3 = (cr2 + ci3);
			di2 = (ci2 + cr3);
			di3 = (ci2 - cr3);
			*ch.offset((((t9 - 1))) as isize) = fma(((*wa1.offset((((i - 2))) as isize))), dr2, -(((*wa1.offset((((i - 1))) as isize)) * di2)));
			*ch.offset(((t9)) as isize) = fma(((*wa1.offset((((i - 2))) as isize))), di2, (((*wa1.offset((((i - 1))) as isize)) * dr2)));
			*ch.offset((((t10 - 1))) as isize) = fma(((*wa2.offset((((i - 2))) as isize))), dr3, -(((*wa2.offset((((i - 1))) as isize)) * di3)));
			*ch.offset(((t10)) as isize) = fma(((*wa2.offset((((i - 2))) as isize))), di3, (((*wa2.offset((((i - 1))) as isize)) * dr3)));
			i += 2;
		}
		t1 += ido;
		k += 1;
	}
}
pub unsafe fn dradb4(mut ido: i64, mut l1: i64, mut cc: *mut f64, mut ch: *mut f64, mut wa1: *mut f64, mut wa2: *mut f64, mut wa3: *mut f64) {
	let mut sqrt2: f64 = 0.0;
	let mut t0: i64 = 0;
	let mut t1: i64 = 0;
	let mut t2: i64 = 0;
	let mut t3: i64 = 0;
	let mut t4: i64 = 0;
	let mut t5: i64 = 0;
	let mut t8: i64 = 0;
	let mut t6: i64 = 0;
	let mut k: i64 = 0;
	let mut tr3: f64 = 0.0;
	let mut tr4: f64 = 0.0;
	let mut tr1: f64 = 0.0;
	let mut tr2: f64 = 0.0;
	let mut t7: i64 = 0;
	let mut i: i64 = 0;
	let mut ti1: f64 = 0.0;
	let mut ti2: f64 = 0.0;
	let mut ti3: f64 = 0.0;
	let mut ti4: f64 = 0.0;
	let mut cr3: f64 = 0.0;
	let mut ci3: f64 = 0.0;
	let mut cr2: f64 = 0.0;
	let mut cr4: f64 = 0.0;
	let mut ci2: f64 = 0.0;
	let mut ci4: f64 = 0.0;
	let mut pc = 0;
	loop {
		match pc {
			0 => {
				sqrt2 = 1.4142135623730950488016887242097_f64;
				t0 = (l1 * ido);
				t1 = 0;
				t2 = (ido << 2);
				t3 = 0;
				t6 = (ido << 1);
				k = 0;
				while (k < l1) {
					t4 = (t3 + t6);
					t5 = t1;
					tr3 = ((*cc.offset((((t4 - 1))) as isize)) + (*cc.offset((((t4 - 1))) as isize)));
					tr4 = ((*cc.offset(((t4)) as isize)) + (*cc.offset(((t4)) as isize)));
					tr1 = ((*cc.offset(((t3)) as isize)) - (*cc.offset(((({ t4 += t6; t4 } - 1))) as isize)));
					tr2 = ((*cc.offset(((t3)) as isize)) + (*cc.offset((((t4 - 1))) as isize)));
					*ch.offset(((t5)) as isize) = (tr2 + tr3);
					*ch.offset((({ t5 += t0; t5 })) as isize) = (tr1 - tr4);
					*ch.offset((({ t5 += t0; t5 })) as isize) = (tr2 - tr3);
					*ch.offset((({ t5 += t0; t5 })) as isize) = (tr1 + tr4);
					t1 += ido;
					t3 += t2;
					k += 1;
				}
				if (ido < 2) {
					return ;
				}
				pc = if (ido == 2) { 1 } else { 2 }; continue;
			}
			1 => {
				pc = 4; continue;
			}
			2 => {
				pc = 3; continue;
			}
			3 => {
				t1 = 0;
				k = 0;
				while (k < l1) {
					t5 = ({ t4 = { t3 = ({ t2 = (t1 << 2); t2 } + t6); t3 }; t4 } + t6);
					t7 = t1;
					i = 2;
					while (i < ido) {
						t2 += 2;
						t3 += 2;
						t4 -= 2;
						t5 -= 2;
						t7 += 2;
						ti1 = ((*cc.offset(((t2)) as isize)) + (*cc.offset(((t5)) as isize)));
						ti2 = ((*cc.offset(((t2)) as isize)) - (*cc.offset(((t5)) as isize)));
						ti3 = ((*cc.offset(((t3)) as isize)) - (*cc.offset(((t4)) as isize)));
						tr4 = ((*cc.offset(((t3)) as isize)) + (*cc.offset(((t4)) as isize)));
						tr1 = ((*cc.offset((((t2 - 1))) as isize)) - (*cc.offset((((t5 - 1))) as isize)));
						tr2 = ((*cc.offset((((t2 - 1))) as isize)) + (*cc.offset((((t5 - 1))) as isize)));
						ti4 = ((*cc.offset((((t3 - 1))) as isize)) - (*cc.offset((((t4 - 1))) as isize)));
						tr3 = ((*cc.offset((((t3 - 1))) as isize)) + (*cc.offset((((t4 - 1))) as isize)));
						*ch.offset((((t7 - 1))) as isize) = (tr2 + tr3);
						cr3 = (tr2 - tr3);
						*ch.offset(((t7)) as isize) = (ti2 + ti3);
						ci3 = (ti2 - ti3);
						cr2 = (tr1 - tr4);
						cr4 = (tr1 + tr4);
						ci2 = (ti1 + ti4);
						ci4 = (ti1 - ti4);
						*ch.offset(((({ t8 = (t7 + t0); t8 } - 1))) as isize) = fma(((*wa1.offset((((i - 2))) as isize))), cr2, -(((*wa1.offset((((i - 1))) as isize)) * ci2)));
						*ch.offset(((t8)) as isize) = fma(((*wa1.offset((((i - 2))) as isize))), ci2, (((*wa1.offset((((i - 1))) as isize)) * cr2)));
						*ch.offset(((({ t8 += t0; t8 } - 1))) as isize) = fma(((*wa2.offset((((i - 2))) as isize))), cr3, -(((*wa2.offset((((i - 1))) as isize)) * ci3)));
						*ch.offset(((t8)) as isize) = fma(((*wa2.offset((((i - 2))) as isize))), ci3, (((*wa2.offset((((i - 1))) as isize)) * cr3)));
						*ch.offset(((({ t8 += t0; t8 } - 1))) as isize) = fma(((*wa3.offset((((i - 2))) as isize))), cr4, -(((*wa3.offset((((i - 1))) as isize)) * ci4)));
						*ch.offset(((t8)) as isize) = fma(((*wa3.offset((((i - 2))) as isize))), ci4, (((*wa3.offset((((i - 1))) as isize)) * cr4)));
						i += 2;
					}
					t1 += ido;
					k += 1;
				}
				if ((ido % 2) == 1) {
					return ;
				}
				pc = 4; continue;
			}
			4 => {
				t1 = ido;
				t2 = (ido << 2);
				t3 = (ido - 1);
				t4 = (ido + (ido << 1));
				k = 0;
				while (k < l1) {
					t5 = t3;
					ti1 = ((*cc.offset(((t1)) as isize)) + (*cc.offset(((t4)) as isize)));
					ti2 = ((*cc.offset(((t4)) as isize)) - (*cc.offset(((t1)) as isize)));
					tr1 = ((*cc.offset((((t1 - 1))) as isize)) - (*cc.offset((((t4 - 1))) as isize)));
					tr2 = ((*cc.offset((((t1 - 1))) as isize)) + (*cc.offset((((t4 - 1))) as isize)));
					*ch.offset(((t5)) as isize) = (tr2 + tr2);
					*ch.offset((({ t5 += t0; t5 })) as isize) = (sqrt2 * (tr1 - ti1));
					*ch.offset((({ t5 += t0; t5 })) as isize) = (ti2 + ti2);
					*ch.offset((({ t5 += t0; t5 })) as isize) = ((-(sqrt2)) * (tr1 + ti1));
					t3 += ido;
					t1 += t2;
					t4 += t2;
					k += 1;
				}
				return ;
			}
			_ => {
				pc = 3; continue;
			}
		}
	}
}
pub unsafe fn dradbg(mut ido: i64, mut ip: i64, mut l1: i64, mut idl1: i64, mut cc: *mut f64, mut c1: *mut f64, mut c2: *mut f64, mut ch: *mut f64, mut ch2: *mut f64, mut wa: *mut f64) {
	let mut tpi: f64 = 0.0;
	let mut is: i64 = 0;
	let mut t1: i64 = 0;
	let mut t2: i64 = 0;
	let mut t3: i64 = 0;
	let mut t4: i64 = 0;
	let mut t5: i64 = 0;
	let mut t6: i64 = 0;
	let mut t7: i64 = 0;
	let mut t8: i64 = 0;
	let mut t9: i64 = 0;
	let mut t11: i64 = 0;
	let mut t12: i64 = 0;
	let mut t10: i64 = 0;
	let mut t0: i64 = 0;
	let mut arg: f64 = 0.0;
	let mut dcp: f64 = 0.0;
	let mut dsp: f64 = 0.0;
	let mut nbd: i64 = 0;
	let mut ipp2: i64 = 0;
	let mut ipph: i64 = 0;
	let mut k: i64 = 0;
	let mut i: i64 = 0;
	let mut j: i64 = 0;
	let mut ar1: f64 = 0.0;
	let mut ai1: f64 = 0.0;
	let mut l: i64 = 0;
	let mut ar1h: f64 = 0.0;
	let mut ik: i64 = 0;
	let mut dc2: f64 = 0.0;
	let mut ds2: f64 = 0.0;
	let mut ar2: f64 = 0.0;
	let mut ai2: f64 = 0.0;
	let mut ar2h: f64 = 0.0;
	let mut idij: i64 = 0;
	let mut pc = 0;
	loop {
		match pc {
			0 => {
				tpi = 6.28318530717958647692528676655900577_f64;
				t10 = (ip * ido);
				t0 = (l1 * ido);
				arg = (tpi / ((ip) as f64));
				dcp = cos(arg);
				dsp = sin(arg);
				nbd = ((ido - 1) >> 1);
				ipp2 = ip;
				ipph = ((ip + 1) >> 1);
				pc = if (ido < l1) { 1 } else { 2 }; continue;
			}
			1 => {
				pc = 4; continue;
			}
			2 => {
				pc = 3; continue;
			}
			3 => {
				t1 = 0;
				t2 = 0;
				k = 0;
				while (k < l1) {
					t3 = t1;
					t4 = t2;
					i = 0;
					while (i < ido) {
						*ch.offset(((t3)) as isize) = (*cc.offset(((t4)) as isize));
						t3 += 1;
						t4 += 1;
						i += 1;
					}
					t1 += ido;
					t2 += t10;
					k += 1;
				}
				pc = 6; continue;
			}
			4 => {
				t1 = 0;
				i = 0;
				while (i < ido) {
					t2 = t1;
					t3 = t1;
					k = 0;
					while (k < l1) {
						*ch.offset(((t2)) as isize) = (*cc.offset(((t3)) as isize));
						t2 += ido;
						t3 += t10;
						k += 1;
					}
					t1 += 1;
					i += 1;
				}
				pc = 6; continue;
			}
			5 => {
				pc = 3; continue;
			}
			6 => {
				t1 = 0;
				t2 = (ipp2 * t0);
				t7 = { t5 = (ido << 1); t5 };
				j = 1;
				while (j < ipph) {
					t1 += t0;
					t2 -= t0;
					t3 = t1;
					t4 = t2;
					t6 = t5;
					k = 0;
					while (k < l1) {
						*ch.offset(((t3)) as isize) = ((*cc.offset((((t6 - 1))) as isize)) + (*cc.offset((((t6 - 1))) as isize)));
						*ch.offset(((t4)) as isize) = ((*cc.offset(((t6)) as isize)) + (*cc.offset(((t6)) as isize)));
						t3 += ido;
						t4 += ido;
						t6 += t10;
						k += 1;
					}
					t5 += t7;
					j += 1;
				}
				pc = if (ido == 1) { 8 } else { 9 }; continue;
			}
			7 => {
				pc = 4; continue;
			}
			8 => {
				pc = 11; continue;
			}
			9 => {
				pc = 10; continue;
			}
			10 => {
				pc = if (nbd < l1) { 13 } else { 14 }; continue;
			}
			11 => {
				ar1 = 1.0_f64;
				ai1 = 0.0_f64;
				t1 = 0;
				t9 = { t2 = (ipp2 * idl1); t2 };
				t3 = ((ip - 1) * idl1);
				l = 1;
				while (l < ipph) {
					t1 += idl1;
					t2 -= idl1;
					ar1h = fma((dcp), ar1, -((dsp * ai1)));
					ai1 = fma((dcp), ai1, ((dsp * ar1)));
					ar1 = ar1h;
					t4 = t1;
					t5 = t2;
					t6 = 0;
					t7 = idl1;
					t8 = t3;
					ik = 0;
					while (ik < idl1) {
						*c2.offset((({ let t_ = t4; t4 += 1; t_ })) as isize) = fma((ar1), (*ch2.offset((({ let t_ = t7; t7 += 1; t_ })) as isize)), (*ch2.offset((({ let t_ = t6; t6 += 1; t_ })) as isize)));
						*c2.offset((({ let t_ = t5; t5 += 1; t_ })) as isize) = (ai1 * (*ch2.offset((({ let t_ = t8; t8 += 1; t_ })) as isize)));
						ik += 1;
					}
					dc2 = ar1;
					ds2 = ai1;
					ar2 = ar1;
					ai2 = ai1;
					t6 = idl1;
					t7 = (t9 - idl1);
					j = 2;
					while (j < ipph) {
						t6 += idl1;
						t7 -= idl1;
						ar2h = fma((dc2), ar2, -((ds2 * ai2)));
						ai2 = fma((dc2), ai2, ((ds2 * ar2)));
						ar2 = ar2h;
						t4 = t1;
						t5 = t2;
						t11 = t6;
						t12 = t7;
						ik = 0;
						while (ik < idl1) {
							{ let (x_, y_) = (ar2, (*ch2.offset((({ let t_ = t11; t11 += 1; t_ })) as isize))); let p_ = &raw mut *c2.offset((({ let t_ = t4; t4 += 1; t_ })) as isize); *p_ = fma(x_, y_, *p_) };
							{ let (x_, y_) = (ai2, (*ch2.offset((({ let t_ = t12; t12 += 1; t_ })) as isize))); let p_ = &raw mut *c2.offset((({ let t_ = t5; t5 += 1; t_ })) as isize); *p_ = fma(x_, y_, *p_) };
							ik += 1;
						}
						j += 1;
					}
					l += 1;
				}
				t1 = 0;
				j = 1;
				while (j < ipph) {
					t1 += idl1;
					t2 = t1;
					ik = 0;
					while (ik < idl1) {
						*ch2.offset(((ik)) as isize) += (*ch2.offset((({ let t_ = t2; t2 += 1; t_ })) as isize));
						ik += 1;
					}
					j += 1;
				}
				t1 = 0;
				t2 = (ipp2 * t0);
				j = 1;
				while (j < ipph) {
					t1 += t0;
					t2 -= t0;
					t3 = t1;
					t4 = t2;
					k = 0;
					while (k < l1) {
						*ch.offset(((t3)) as isize) = ((*c1.offset(((t3)) as isize)) - (*c1.offset(((t4)) as isize)));
						*ch.offset(((t4)) as isize) = ((*c1.offset(((t3)) as isize)) + (*c1.offset(((t4)) as isize)));
						t3 += ido;
						t4 += ido;
						k += 1;
					}
					j += 1;
				}
				pc = if (ido == 1) { 19 } else { 20 }; continue;
			}
			12 => {
				pc = 10; continue;
			}
			13 => {
				pc = 16; continue;
			}
			14 => {
				pc = 15; continue;
			}
			15 => {
				t1 = 0;
				t2 = (ipp2 * t0);
				t7 = 0;
				j = 1;
				while (j < ipph) {
					t1 += t0;
					t2 -= t0;
					t3 = t1;
					t4 = t2;
					t7 += (ido << 1);
					t8 = t7;
					k = 0;
					while (k < l1) {
						t5 = t3;
						t6 = t4;
						t9 = t8;
						t11 = t8;
						i = 2;
						while (i < ido) {
							t5 += 2;
							t6 += 2;
							t9 += 2;
							t11 -= 2;
							*ch.offset((((t5 - 1))) as isize) = ((*cc.offset((((t9 - 1))) as isize)) + (*cc.offset((((t11 - 1))) as isize)));
							*ch.offset((((t6 - 1))) as isize) = ((*cc.offset((((t9 - 1))) as isize)) - (*cc.offset((((t11 - 1))) as isize)));
							*ch.offset(((t5)) as isize) = ((*cc.offset(((t9)) as isize)) - (*cc.offset(((t11)) as isize)));
							*ch.offset(((t6)) as isize) = ((*cc.offset(((t9)) as isize)) + (*cc.offset(((t11)) as isize)));
							i += 2;
						}
						t3 += ido;
						t4 += ido;
						t8 += t10;
						k += 1;
					}
					j += 1;
				}
				pc = 11; continue;
			}
			16 => {
				t1 = 0;
				t2 = (ipp2 * t0);
				t7 = 0;
				j = 1;
				while (j < ipph) {
					t1 += t0;
					t2 -= t0;
					t3 = t1;
					t4 = t2;
					t7 += (ido << 1);
					t8 = t7;
					t9 = t7;
					i = 2;
					while (i < ido) {
						t3 += 2;
						t4 += 2;
						t8 += 2;
						t9 -= 2;
						t5 = t3;
						t6 = t4;
						t11 = t8;
						t12 = t9;
						k = 0;
						while (k < l1) {
							*ch.offset((((t5 - 1))) as isize) = ((*cc.offset((((t11 - 1))) as isize)) + (*cc.offset((((t12 - 1))) as isize)));
							*ch.offset((((t6 - 1))) as isize) = ((*cc.offset((((t11 - 1))) as isize)) - (*cc.offset((((t12 - 1))) as isize)));
							*ch.offset(((t5)) as isize) = ((*cc.offset(((t11)) as isize)) - (*cc.offset(((t12)) as isize)));
							*ch.offset(((t6)) as isize) = ((*cc.offset(((t11)) as isize)) + (*cc.offset(((t12)) as isize)));
							t5 += ido;
							t6 += ido;
							t11 += t10;
							t12 += t10;
							k += 1;
						}
						i += 2;
					}
					j += 1;
				}
				pc = 11; continue;
			}
			17 => {
				pc = 15; continue;
			}
			18 => {
				pc = 16; continue;
			}
			19 => {
				pc = 22; continue;
			}
			20 => {
				pc = 21; continue;
			}
			21 => {
				pc = if (nbd < l1) { 24 } else { 25 }; continue;
			}
			22 => {
				if (ido == 1) {
					return ;
				}
				ik = 0;
				while (ik < idl1) {
					*c2.offset(((ik)) as isize) = (*ch2.offset(((ik)) as isize));
					ik += 1;
				}
				t1 = 0;
				j = 1;
				while (j < ip) {
					t2 = { t1 += t0; t1 };
					k = 0;
					while (k < l1) {
						*c1.offset(((t2)) as isize) = (*ch.offset(((t2)) as isize));
						t2 += ido;
						k += 1;
					}
					j += 1;
				}
				pc = if (nbd > l1) { 30 } else { 31 }; continue;
			}
			23 => {
				pc = 21; continue;
			}
			24 => {
				pc = 27; continue;
			}
			25 => {
				pc = 26; continue;
			}
			26 => {
				t1 = 0;
				t2 = (ipp2 * t0);
				j = 1;
				while (j < ipph) {
					t1 += t0;
					t2 -= t0;
					t3 = t1;
					t4 = t2;
					k = 0;
					while (k < l1) {
						t5 = t3;
						t6 = t4;
						i = 2;
						while (i < ido) {
							t5 += 2;
							t6 += 2;
							*ch.offset((((t5 - 1))) as isize) = ((*c1.offset((((t5 - 1))) as isize)) - (*c1.offset(((t6)) as isize)));
							*ch.offset((((t6 - 1))) as isize) = ((*c1.offset((((t5 - 1))) as isize)) + (*c1.offset(((t6)) as isize)));
							*ch.offset(((t5)) as isize) = ((*c1.offset(((t5)) as isize)) + (*c1.offset((((t6 - 1))) as isize)));
							*ch.offset(((t6)) as isize) = ((*c1.offset(((t5)) as isize)) - (*c1.offset((((t6 - 1))) as isize)));
							i += 2;
						}
						t3 += ido;
						t4 += ido;
						k += 1;
					}
					j += 1;
				}
				pc = 22; continue;
			}
			27 => {
				t1 = 0;
				t2 = (ipp2 * t0);
				j = 1;
				while (j < ipph) {
					t1 += t0;
					t2 -= t0;
					t3 = t1;
					t4 = t2;
					i = 2;
					while (i < ido) {
						t3 += 2;
						t4 += 2;
						t5 = t3;
						t6 = t4;
						k = 0;
						while (k < l1) {
							*ch.offset((((t5 - 1))) as isize) = ((*c1.offset((((t5 - 1))) as isize)) - (*c1.offset(((t6)) as isize)));
							*ch.offset((((t6 - 1))) as isize) = ((*c1.offset((((t5 - 1))) as isize)) + (*c1.offset(((t6)) as isize)));
							*ch.offset(((t5)) as isize) = ((*c1.offset(((t5)) as isize)) + (*c1.offset((((t6 - 1))) as isize)));
							*ch.offset(((t6)) as isize) = ((*c1.offset(((t5)) as isize)) - (*c1.offset((((t6 - 1))) as isize)));
							t5 += ido;
							t6 += ido;
							k += 1;
						}
						i += 2;
					}
					j += 1;
				}
				pc = 22; continue;
			}
			28 => {
				pc = 26; continue;
			}
			29 => {
				pc = 27; continue;
			}
			30 => {
				pc = 33; continue;
			}
			31 => {
				pc = 32; continue;
			}
			32 => {
				is = ((-(ido)) - 1);
				t1 = 0;
				j = 1;
				while (j < ip) {
					is += ido;
					t1 += t0;
					idij = is;
					t2 = t1;
					i = 2;
					while (i < ido) {
						t2 += 2;
						idij += 2;
						t3 = t2;
						k = 0;
						while (k < l1) {
							*c1.offset((((t3 - 1))) as isize) = fma(((*wa.offset((((idij - 1))) as isize))), (*ch.offset((((t3 - 1))) as isize)), -(((*wa.offset(((idij)) as isize)) * (*ch.offset(((t3)) as isize)))));
							*c1.offset(((t3)) as isize) = fma(((*wa.offset((((idij - 1))) as isize))), (*ch.offset(((t3)) as isize)), (((*wa.offset(((idij)) as isize)) * (*ch.offset((((t3 - 1))) as isize)))));
							t3 += ido;
							k += 1;
						}
						i += 2;
					}
					j += 1;
				}
				return ;
				pc = 33; continue;
			}
			33 => {
				is = ((-(ido)) - 1);
				t1 = 0;
				j = 1;
				while (j < ip) {
					is += ido;
					t1 += t0;
					t2 = t1;
					k = 0;
					while (k < l1) {
						idij = is;
						t3 = t2;
						i = 2;
						while (i < ido) {
							idij += 2;
							t3 += 2;
							*c1.offset((((t3 - 1))) as isize) = fma(((*wa.offset((((idij - 1))) as isize))), (*ch.offset((((t3 - 1))) as isize)), -(((*wa.offset(((idij)) as isize)) * (*ch.offset(((t3)) as isize)))));
							*c1.offset(((t3)) as isize) = fma(((*wa.offset((((idij - 1))) as isize))), (*ch.offset(((t3)) as isize)), (((*wa.offset(((idij)) as isize)) * (*ch.offset((((t3 - 1))) as isize)))));
							i += 2;
						}
						t2 += ido;
						k += 1;
					}
					j += 1;
				}
				return ;
			}
			_ => {
				pc = 32; continue;
			}
		}
	}
}
pub unsafe fn drftb1(mut n: i64, mut c: *mut f64, mut ch: *mut f64, mut wa: *mut f64, mut ifac: *mut i64) {
	let mut nf: i64 = 0;
	let mut na: i64 = 0;
	let mut l1: i64 = 0;
	let mut iw: i64 = 0;
	let mut k1: i64 = 0;
	let mut ip: i64 = 0;
	let mut l2: i64 = 0;
	let mut ido: i64 = 0;
	let mut idl1: i64 = 0;
	let mut ix2: i64 = 0;
	let mut ix3: i64 = 0;
	let mut i: i64 = 0;
	let mut pc = 0;
	loop {
		match pc {
			0 => {
				nf = (*ifac.offset(((1)) as isize));
				na = 0;
				l1 = 1;
				iw = 1;
				k1 = 0;
				pc = 1; continue;
			}
			1 => {
				pc = if (k1 < nf) { 2 } else { 4 }; continue;
			}
			2 => {
				ip = (*ifac.offset((((k1 + 2))) as isize));
				l2 = (ip * l1);
				ido = (n / l2);
				idl1 = (ido * l1);
				pc = if (ip != 4) { 5 } else { 6 }; continue;
			}
			3 => {
				k1 += 1;
				pc = 1; continue;
			}
			4 => {
				if (na == 0) {
					return ;
				}
				i = 0;
				while (i < n) {
					*c.offset(((i)) as isize) = (*ch.offset(((i)) as isize));
					i += 1;
				}
				return ;
			}
			5 => {
				pc = 8; continue;
			}
			6 => {
				pc = 7; continue;
			}
			7 => {
				ix2 = (iw + ido);
				ix3 = (ix2 + ido);
				if (na != 0) {
					dradb4(ido, l1, ch, c, wa.offset(((iw)) as isize).offset((-(1)) as isize), wa.offset(((ix2)) as isize).offset((-(1)) as isize), wa.offset(((ix3)) as isize).offset((-(1)) as isize));
				} else {
					dradb4(ido, l1, c, ch, wa.offset(((iw)) as isize).offset((-(1)) as isize), wa.offset(((ix2)) as isize).offset((-(1)) as isize), wa.offset(((ix3)) as isize).offset((-(1)) as isize));
				}
				na = (1 - na);
				pc = 10; continue;
			}
			8 => {
				pc = if (ip != 2) { 12 } else { 13 }; continue;
			}
			9 => {
				pc = 7; continue;
			}
			10 => {
				l1 = l2;
				iw += ((ip - 1) * ido);
				pc = 3; continue;
			}
			11 => {
				pc = 8; continue;
			}
			12 => {
				pc = 15; continue;
			}
			13 => {
				pc = 14; continue;
			}
			14 => {
				if (na != 0) {
					dradb2(ido, l1, ch, c, wa.offset(((iw)) as isize).offset((-(1)) as isize));
				} else {
					dradb2(ido, l1, c, ch, wa.offset(((iw)) as isize).offset((-(1)) as isize));
				}
				na = (1 - na);
				pc = 10; continue;
			}
			15 => {
				pc = if (ip != 3) { 18 } else { 19 }; continue;
			}
			16 => {
				pc = 14; continue;
			}
			17 => {
				pc = 15; continue;
			}
			18 => {
				pc = 21; continue;
			}
			19 => {
				pc = 20; continue;
			}
			20 => {
				ix2 = (iw + ido);
				if (na != 0) {
					dradb3(ido, l1, ch, c, wa.offset(((iw)) as isize).offset((-(1)) as isize), wa.offset(((ix2)) as isize).offset((-(1)) as isize));
				} else {
					dradb3(ido, l1, c, ch, wa.offset(((iw)) as isize).offset((-(1)) as isize), wa.offset(((ix2)) as isize).offset((-(1)) as isize));
				}
				na = (1 - na);
				pc = 10; continue;
			}
			21 => {
				if (na != 0) {
					dradbg(ido, ip, l1, idl1, ch, ch, ch, c, c, wa.offset(((iw)) as isize).offset((-(1)) as isize));
				} else {
					dradbg(ido, ip, l1, idl1, c, c, c, ch, ch, wa.offset(((iw)) as isize).offset((-(1)) as isize));
				}
				if (ido == 1) {
					na = (1 - na);
				}
				pc = 10; continue;
			}
			22 => {
				pc = 20; continue;
			}
			_ => {
				pc = 21; continue;
			}
		}
	}
}
}
