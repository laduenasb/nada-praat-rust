// Praat 7.0.04, dwtools/SpeechSynthesizer.cpp y praat_David_init.cpp
// Copyright (C) 1993-2026 David Weenink, 2012,2013,2015-2026 Paul Boersma
// SPDX-License-Identifier: GPL-3.0-or-later
/// buffer_to_Sound antes de Sound_resample.
pub struct Sonido {
    pub dx: f64,
    pub x1: f64,
    pub xmax: f64,
    pub muestras: Vec<f64>,
}

pub fn buffer_to_sound(wav: &[i16], frecuencia: f64) -> Sonido {
    let dx = 1.0 / frecuencia;
    Sonido {
        dx,
        x1: dx / 2.0,
        xmax: wav.len() as f64 * dx,
        muestras: wav.iter().map(|&v| f64::from(v) / 32768.0).collect(),
    }
}

/// Último recorrido de SpeechSynthesizer_getPhonemesFromText, cuarta capa.
pub fn concatenar(etiquetas: &[&str], espacios: bool) -> Result<String, &'static str> {
    if etiquetas.is_empty() {
        return Err("There are no phonemes in the tier.\nPhonemes not generated.");
    }
    let mut cadena = String::new();
    for (i, &etiqueta) in etiquetas.iter().enumerate() {
        let quedan = i+1 < etiquetas.len();
        if etiqueta.is_empty() {
            if i > 0 && quedan {
                cadena.push_str(if espacios { "  " } else { " " });
            }
        } else {
            cadena.push_str(etiqueta);
            if espacios && quedan { cadena.push(' '); }
        }
    }
    Ok(cadena)
}

// fon/Sound.cpp, Copyright (C) 1992-2025 Paul Boersma. GPL-3.0-or-later.
// Sound_upsample y Sound_resample para un canal con xmin cero.
impl Sonido {
    fn filtrar(&self, factor: f64, doble: bool) -> Result<Vec<f64>,String> {
        let nx=self.muestras.len();
        let n=(nx+2000).next_power_of_two();
        let escala=if doble {2} else {1};
        let mut datos=vec![0.;escala*n];
        datos[1000..1000+nx].copy_from_slice(&self.muestras);
        praat_numeros::NUMrealft(&mut datos[..n],1);
        if doble {
            let inicio=(n as f64*0.95).floor() as usize;
            for i in inicio+1..=n { datos[i-1]*=(n-i) as f64/(n-inicio) as f64; }
        } else {
            let corte=(factor*n as f64).floor() as usize;
            if corte==0 { return Err("Invalid filter index".into()); }
            datos[corte-1..].fill(0.);
        }
        datos[1]=0.;
        praat_numeros::NUMrealft(&mut datos,-1);
        let normalizar=1./n as f64;
        Ok(datos[escala*1000..escala*(1000+nx)].iter().map(|x|x*normalizar).collect())
    }

    pub fn remuestrear(self, hz: f64, precision: i64) -> Result<Self,String> {
        let factor=hz*self.dx;
        if (factor-2.).abs()<1e-6 {
            let dx=self.dx/2.;
            let x1=self.x1-0.5*(self.dx-dx);
            return Ok(Self {dx,x1,xmax:self.xmax,muestras:self.filtrar(factor,true)?});
        }
        if (factor-1.).abs()<1e-6 { return Ok(self); }
        let n=(self.xmax*hz).round() as usize;
        if n==0 { return Err("The resampled Sound would have no samples.".into()); }
        let y=if factor<1. { self.filtrar(factor,false)? } else {self.muestras};
        let dx=1./hz;
        let x1=0.5*(self.xmax-(n-1) as f64/hz);
        let mut muestras=Vec::new();
        muestras.try_reserve_exact(n).map_err(|_|"Sound not resampled.")?;
        for i in 0..n {
            let x=(i as f64).mul_add(dx,x1);
            let index=(x-self.x1)/self.dx+1.;
            muestras.push(if precision<=1 {
                let j=index.floor() as usize;
                let frac=index-j as f64;
                if j<1 || j>=y.len() {0.} else {(1.-frac).mul_add(y[j-1],frac*y[j])}
            } else { praat_numeros::NUM_interpolate_sinc(&y,index,precision) });
        }
        Ok(Self {dx,x1,xmax:self.xmax,muestras})
    }
}
