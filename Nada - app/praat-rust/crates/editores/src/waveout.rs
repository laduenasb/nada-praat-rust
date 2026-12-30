// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_audio.cpp, rama Windows MME. Copyright (C) 1992-2026 Paul Boersma.
use crate::{Altavoz, Aviso, Melder_flushError, Melder_backgrounding, ReproduccionPcm,
    ajustes_audio, XtAddWorkProc, XtRemoveWorkProc,
    batch, pon_altavoz, prepara_reproduccion_windows};
use praat_melder::error::{Context, MelderError, R};
use praat_objetos::clases::Sound;
use praat_ordenes::comun::messageName;
use std::{cell::{Cell, RefCell}, mem::{self, size_of}, ptr, rc::Rc, time::{Duration, Instant}};
use windows_sys::Win32::Media::{*, Audio::*};

const TAM: u32 = size_of::<WAVEHDR>() as u32;
const PAUSA: Duration = Duration::from_millis(10);

fn formato(frecuencia: i64, canales: usize) -> R<WAVEFORMATEX> {
    let mal = || MelderError("Bad sound format.".into());
    let hz = u32::try_from(frecuencia).ok().filter(|h| *h > 0).ok_or_else(mal)?;
    let n = u16::try_from(canales).ok().filter(|n| *n > 0).ok_or_else(mal)?;
    let paso = n.checked_mul(2).ok_or_else(mal)?;
    Ok(WAVEFORMATEX { wFormatTag: 1, nChannels: n, nSamplesPerSec: hz,
        nAvgBytesPerSec: hz.checked_mul(paso.into()).ok_or_else(mal)?,
        nBlockAlign: paso, wBitsPerSample: 16, cbSize: 0 })
}

fn error(codigo: u32) -> MelderError {
    MelderError(match codigo {
        MMSYSERR_BADDEVICEID => "Cannot play a sound. Perhaps another program is playing a sound at the same time?".into(),
        MMSYSERR_NODRIVER => "This computer probably has no sound card.".into(),
        MMSYSERR_NOMEM => "Not enough free memory to play any sound at all.".into(),
        _ => format!("waveOut error {codigo}."),
    })
}

fn abre_con<D>(pcm: &mut ReproduccionPcm, abrir: impl Fn(&WAVEFORMATEX) -> Result<D,u32>) -> R<D> {
    match abrir(&formato(pcm.frecuencia, pcm.canales)?) {
        Ok(d) => Ok(d),
        Err(WAVERR_BADFORMAT) if pcm.canales != 2 => {
            let d = abrir(&formato(pcm.frecuencia, 2)?).map_err(error)?;
            pcm.convierte_a_estereo()?;
            Ok(d)
        }
        Err(c) => Err(error(c)),
    }
}

trait Salida {
    fn posicion(&self) -> R<Option<i64>>; // None al recibir WHDR_DONE
    fn terminada(&self) -> bool;
    fn cierra(&mut self, completa: bool);
}

// El controlador conserva ambas direcciones hasta waveOutUnprepareHeader.
// La cabecera de Windows está empaquetada. Alineamos dwFlags para su lectura.
#[repr(C, align(8))]
struct Cabecera(WAVEHDR);
struct Wave {
    h: HWAVEOUT,
    cab: *mut Cabecera,
    datos: Vec<i16>,
    preparada: bool,
    paso: u32,
    hz: u32,
}

impl Wave {
    fn abre(fmt: &WAVEFORMATEX) -> Result<Self,u32> {
        let mut h = ptr::null_mut();
        // CALLBACK_NULL: no hay callbacks de Rust desde el hilo del dispositivo.
        let c = unsafe { waveOutOpen(&mut h, WAVE_MAPPER, fmt, 0, 0, WAVE_ALLOWSYNC) };
        if c != 0 { return Err(c); }
        Ok(Self { h, cab: ptr::null_mut(), datos: Vec::new(), preparada: false,
            paso: fmt.nBlockAlign.into(), hz: fmt.nSamplesPerSec })
    }
    fn inicia(pcm: &mut ReproduccionPcm) -> R<Self> {
        let mut d = abre_con(pcm, Self::abre)?;
        let bytes = u32::try_from(pcm.muestras.len()).ok().and_then(|n| n.checked_mul(2))
            .ok_or_else(|| MelderError("Sound too long for waveOut.".into()))?;
        d.datos = mem::take(&mut pcm.muestras);
        d.cab = Box::into_raw(Box::new(Cabecera(WAVEHDR {
            lpData: d.datos.as_mut_ptr().cast(), dwBufferLength: bytes, dwLoops: 1,
            ..Default::default()
        })));
        // Las asignaciones no se mueven ni se redimensionan mientras suena.
        unsafe {
            let c = waveOutPrepareHeader(d.h, d.cab.cast(), TAM);
            if c != 0 { return Err(error(c)); }
            d.preparada = true;
            let c = waveOutWrite(d.h, d.cab.cast(), TAM);
            if c != 0 { return Err(error(c)); }
        }
        Ok(d)
    }
}

fn posicion_en(t: MMTIME, paso: u32, hz: u32) -> R<i64> {
    // El controlador puede sustituir TIME_BYTES por otra unidad.
    unsafe { match t.wType {
        TIME_BYTES => Ok(i64::from(t.u.cb / paso)),
        TIME_SAMPLES => Ok(i64::from(t.u.sample)),
        TIME_MS => Ok((u64::from(t.u.ms) * u64::from(hz) / 1000) as i64),
        _ => Err(MelderError("Unknown waveOut position unit.".into())),
    }}
}

impl Salida for Wave {
    fn terminada(&self) -> bool {
        !self.preparada || unsafe { ptr::addr_of!((*self.cab).0.dwFlags).read_volatile() & WHDR_DONE != 0 }
    }
    fn posicion(&self) -> R<Option<i64>> {
        if self.terminada() { return Ok(None); }
        unsafe {
            let mut t = MMTIME { wType: TIME_BYTES, ..Default::default() };
            let c = waveOutGetPosition(self.h, &mut t, size_of::<MMTIME>() as u32);
            if c != 0 { return Err(error(c)); }
            posicion_en(t, self.paso, self.hz).map(Some)
        }
    }
    fn cierra(&mut self, completa: bool) {
        if self.h.is_null() { return; }
        unsafe {
            if self.preparada {
                // Reiniciar al final natural puede truncar los últimos 20 ms.
                if !completa { waveOutReset(self.h); }
                let mut c = waveOutUnprepareHeader(self.h, self.cab.cast(), TAM);
                if c == WAVERR_STILLPLAYING {
                    waveOutReset(self.h);
                    c = waveOutUnprepareHeader(self.h, self.cab.cast(), TAM);
                }
                self.preparada = false;
                if c != 0 {
                    // Si sigue en manos del controlador es inseguro liberar el bloque.
                    mem::forget(mem::take(&mut self.datos));
                    self.cab = ptr::null_mut();
                }
            }
            waveOutClose(self.h);
            self.h = ptr::null_mut();
            if !self.cab.is_null() { drop(Box::from_raw(self.cab)); self.cab = ptr::null_mut(); }
        }
    }
}
impl Drop for Wave { fn drop(&mut self) { self.cierra(false); } }

struct Sesion<D> {
    salida: RefCell<D>,
    pcm: ReproduccionPcm,
    aviso: Option<Aviso>,
    total: i64,
    actual: Cell<i64>,
    tarea: Cell<Option<usize>>,
}
type Activa<D> = Rc<RefCell<Option<Rc<Sesion<D>>>>>;

fn termina<D: Salida>(activa: &Activa<D>) {
    let anterior = activa.borrow_mut().take();
    if let Some(s) = anterior {
        if let Some(id) = s.tarea.take() { XtRemoveWorkProc(id); }
        let n = s.actual.get();
        s.salida.borrow_mut().cierra(n == s.total);
        s.pcm.avisa(s.aviso.as_ref(), n.clamp(1, s.total), false);
    }
}

fn paso<D: Salida>(activa: &Activa<D>, s: &Rc<Sesion<D>>) -> R<bool> {
    let posicion = s.salida.borrow().posicion();
    match posicion {
        Ok(None) => s.actual.set(s.total),
        Ok(Some(n)) => {
            s.actual.set(n);
            let sigue = s.pcm.avisa(s.aviso.as_ref(), n, true);
            // Un aviso puede parar o sustituir la reproducción.
            if !activa.borrow().as_ref().is_some_and(|a| Rc::ptr_eq(a,s)) { return Ok(false); }
            if sigue { return Ok(true); }
        }
        Err(e) => { termina(activa); return Err(e); }
    }
    termina(activa);
    Ok(false)
}

// interruptedByEscapeKey, melder_audio.cpp. En la espera de guiones Praat
// ignora los clics y despacha los otros mensajes que no son teclas.
fn escape() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let mut m = MSG::default();
    if unsafe { PeekMessageW(&mut m, ptr::null_mut(), 0, 0, PM_REMOVE) } == 0 { return false; }
    match m.message {
        WM_KEYDOWN => m.wParam as u16 == 0x1b,
        WM_LBUTTONDOWN | WM_NCLBUTTONDOWN => false,
        WM_QUIT => { unsafe { PostQuitMessage(m.wParam as i32); } true }
        _ => { crate::XtDispatchEvent(&m); false }
    }
}

fn espera_fin<D: Salida>(activa: &Activa<D>, s: &Rc<Sesion<D>>, lote: bool,
    mut espera: impl FnMut() -> f64, mut interrumpe: impl FnMut() -> bool) {
    let vigente = || activa.borrow().as_ref().is_some_and(|a| Rc::ptr_eq(a, s));
    while vigente() {
        if s.salida.borrow().terminada() {
            s.actual.set(s.total);
            termina(activa);
            break;
        }
        let segundos = espera();
        if lote { continue; }
        let n = (segundos * s.pcm.frecuencia as f64) as i64;
        s.actual.set(n);
        if !s.pcm.avisa(s.aviso.as_ref(), n, true) {
            if vigente() { termina(activa); }
            break;
        }
        if vigente() && interrumpe() && vigente() {
            crate::MelderAudio_stopPlaying(crate::MelderAudio_EXPLICIT);
            if vigente() { termina(activa); }
            break;
        }
    }
}

#[derive(Default)]
struct AltavozWindows(Activa<Wave>);
impl AltavozWindows {
    fn reproduce(&self, sonido: &Sound, tmin: f64, tmax: f64, aviso: Option<Aviso>, espera: bool) -> R<()> {
        let preferencias = ajustes_audio::salida();
        let Some(pcm) = prepara_reproduccion_windows(sonido,tmin,tmax,
            preferencias.antes, preferencias.despues, || termina(&self.0))? else { return Ok(()); };
        self.toca_pcm(pcm, aviso, espera).context(|| format!("{}: not played.", messageName(sonido)))
    }
}
impl Altavoz for AltavozWindows {
    fn toca_pcm(&self, mut pcm: ReproduccionPcm, aviso: Option<Aviso>, espera: bool) -> R<()> {
        termina(&self.0);
        if pcm.canales == 0 || pcm.muestras.is_empty() || pcm.muestras.len() % pcm.canales != 0 {
            return Err(MelderError("Invalid PCM buffer.".into()));
        }
        pcm.avisa_inicio(aviso.as_ref());
        let total = pcm.fotogramas() as i64;
        let salida = match Wave::inicia(&mut pcm) {
            Ok(d) => d,
            Err(e) => {
                pcm.avisa(aviso.as_ref(),0,false);
                return Err(e).context(|| "16-bit audio not played.".into());
            }
        };
        let s = Rc::new(Sesion { salida: RefCell::new(salida), pcm, aviso, total,
            actual: Cell::new(0), tarea: Cell::new(None) });
        let activa = self.0.clone();
        *activa.borrow_mut() = Some(s.clone());
        let nivel = ajustes_audio::nivel(batch(), Melder_backgrounding() || espera);
        if nivel < 3 {
            let inicio = Instant::now();
            espera_fin(&activa, &s, nivel == 0, || {
                std::thread::sleep(PAUSA);
                inicio.elapsed().as_secs_f64()
            }, || nivel == 2 && escape());
        } else {
            let anterior = Cell::new(None::<Instant>);
            let sesion = s.clone();
            let id = XtAddWorkProc(move || {
                if anterior.get().is_none_or(|t| t.elapsed() >= PAUSA) {
                    anterior.set(Some(Instant::now()));
                    if let Err(e) = paso(&activa,&sesion) { Melder_flushError(&e,""); }
                }
                if sesion.tarea.get().is_some() { std::thread::sleep(PAUSA); }
                // termina ya retiró esta tarea, incluso si se reutilizó el índice.
                false
            });
            s.tarea.set(Some(id));
        }
        Ok(())
    }
    fn toca(&self, sonido: &Sound, tmin: f64, tmax: f64, aviso: Option<Aviso>) {
        if let Err(e) = self.reproduce(sonido,tmin,tmax,aviso,false) { Melder_flushError(&e,""); }
    }
    fn toca_con_aviso(&self, sonido: &Sound, tmin: f64, tmax: f64, aviso: Aviso) -> R<()> {
        self.reproduce(sonido, tmin, tmax, Some(aviso), false)
    }
    fn toca_seleccion(&self, sonido: &Sound, a: f64, b: f64, espera: bool) -> R<()> {
        self.reproduce(sonido,a,b,None,espera)
    }
    fn suena(&self) -> bool { self.0.borrow().is_some() }
    fn para(&self, _: bool) { termina(&self.0); }
}
pub fn instala() { pon_altavoz(Some(Rc::new(AltavozWindows::default()))); }

#[cfg(test)]
mod pruebas {
    use super::*;
    use praat_ordenes::fon::Sound_createSimple;

    fn bloque(n: i64) -> ReproduccionPcm {
        let s = Sound_createSimple(n,0.01,8000.0).unwrap();
        prepara_reproduccion_windows(&s,0.0,0.01,0.0,0.0,||{}).unwrap().unwrap()
    }
    #[test]
    fn formato_y_unidades() {
        let f = formato(48000, 6).unwrap();
        let (paso,bytes) = (f.nBlockAlign,f.nAvgBytesPerSec);
        assert_eq!((paso,bytes),(12,576000));
        assert!(formato(48000,65536).is_err());
        assert!(formato(0,2).is_err());
        assert!(formato(i64::from(u32::MAX),2).is_err());
        for (unidad,n) in [(TIME_BYTES,5760),(TIME_MS,10),(TIME_SAMPLES,480)] {
            let t = MMTIME { wType: unidad, u: MMTIME_0 { cb:n } };
            assert_eq!(posicion_en(t,12,48000).unwrap(),480);
        }
    }
    #[test]
    fn reintento_solo_tras_formato_rechazado() {
        for n in [1,2,3] {
            let mut pcm = bloque(n);
            let llamadas = RefCell::new(Vec::new());
            let resultado = abre_con(&mut pcm, |f| {
                let canales = f.nChannels;
                llamadas.borrow_mut().push(canales);
                if llamadas.borrow().len() == 1 { Err(WAVERR_BADFORMAT) } else { Ok(()) }
            });
            assert_eq!(resultado.is_ok(),n != 2);
            assert_eq!(llamadas.into_inner(),if n == 2 { vec![2] } else { vec![n as u16,2] });
            assert_eq!(pcm.muestras.len(),160);
        }
        let mut pcm = bloque(3);
        let llamadas = Cell::new(0);
        assert!(abre_con::<()>(&mut pcm, |_| { llamadas.set(llamadas.get()+1); Err(MMSYSERR_NODRIVER) }).is_err());
        assert_eq!((llamadas.get(),pcm.canales),(1,3));
        assert!(abre_con::<()>(&mut pcm, |_| Err(WAVERR_BADFORMAT)).is_err());
        assert_eq!(pcm.canales,3);
    }
    #[derive(Default)]
    struct Simulada { n: Cell<i64>, cierres: Vec<bool> }
    impl Salida for Simulada {
        fn terminada(&self) -> bool { self.n.get() == 80 }
        fn posicion(&self) -> R<Option<i64>> {
            match self.n.get() {
                -1 => Err(error(MMSYSERR_NODRIVER)),
                80 => Ok(None),
                n => Ok(Some(n)),
            }
        }
        fn cierra(&mut self, completa: bool) { self.cierres.push(completa); }
    }
    fn inicia(aviso: Aviso) -> (Activa<Simulada>,Rc<Sesion<Simulada>>) {
        let pcm = bloque(1);
        pcm.avisa_inicio(Some(&aviso));
        let s = Rc::new(Sesion { pcm, aviso: Some(aviso), total: 80, actual: Cell::new(0),
            tarea: Cell::new(None), salida: RefCell::new(Simulada::default()) });
        (Rc::new(RefCell::new(Some(s.clone()))),s)
    }
    #[test]
    fn lote_no_avisa_avance_y_escape_interrumpe() {
        for lote in [true, false] {
            let fases = Rc::new(RefCell::new(Vec::new()));
            let copia = fases.clone();
            let (activa, s) = inicia(Rc::new(move |fase, _, _, _| { copia.borrow_mut().push(fase); 1 }));
            if lote { s.salida.borrow().n.set(80); }
            espera_fin(&activa, &s, lote, || 0.005, || { assert!(!lote); true });
            assert_eq!(*fases.borrow(), if lote { vec![1,3] } else { vec![1,2,3] });
            assert!(activa.borrow().is_none());
            assert_eq!(s.salida.borrow().cierres, [lote]);
        }
    }
    #[test]
    fn fin_natural_sin_reset_y_parada_por_callback() {
        for sigue in [0,1] {
            let eventos = Rc::new(RefCell::new(Vec::new()));
            let registro = eventos.clone();
            let (activa,s) = inicia(Rc::new(move |fase,_,_,t| {
                registro.borrow_mut().push((fase,t)); sigue
            }));
            s.salida.borrow().n.set(40);
            assert_eq!(paso(&activa,&s).unwrap(),sigue == 1);
            if sigue == 1 {
                s.salida.borrow().n.set(80);
                assert!(!paso(&activa,&s).unwrap());
            }
            termina(&activa);
            assert!(activa.borrow().is_none());
            assert_eq!(s.salida.borrow().cierres,vec![sigue == 1]);
            let eventos = eventos.borrow();
            assert_eq!(eventos.iter().map(|e|e.0).collect::<Vec<_>>(),[1,2,3]);
            assert!((eventos[2].1 - if sigue == 1 {0.01} else {0.005}).abs() < 1e-12);
        }
    }
    #[test]
    fn fallo_de_posicion_cierra_una_vez() {
        let (activa,s) = inicia(Rc::new(|_,_,_,_|1));
        s.salida.borrow().n.set(-1);
        assert!(paso(&activa,&s).is_err());
        termina(&activa);
        assert_eq!(s.salida.borrow().cierres,[false]);
    }
    #[test]
    fn parada_durante_aviso_no_cierra_sesion_siguiente() {
        let activa: Activa<Simulada> = Default::default();
        let copia = activa.clone();
        let (_,otra) = inicia(Rc::new(|_,_,_,_|1));
        let siguiente = otra.clone();
        let (_,s) = inicia(Rc::new(move |fase,_,_,_| {
            if fase == 2 {
                termina(&copia);
                *copia.borrow_mut() = Some(siguiente.clone());
            }
            0
        }));
        *activa.borrow_mut() = Some(s.clone());
        assert!(!paso(&activa,&s).unwrap());
        assert_eq!(s.salida.borrow().cierres,[false]);
        assert!(otra.salida.borrow().cierres.is_empty());
        termina(&activa);
    }
}
