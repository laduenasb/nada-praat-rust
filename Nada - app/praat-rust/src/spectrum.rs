// SPDX-License-Identifier: GPL-3.0-or-later
// Direct Rust translation, 2026-12-26, from Praat 7.0.04, praat/praat 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7.
// fon/Spectrum.cpp, Paul Boersma: centro de gravedad, momentos centrales, desviación, asimetría y curtosis. See COPYING.
use super::num::Spectrum;

impl Spectrum{
    fn energies(&self,power:f64)->impl Iterator<Item=(f64,f64)>+'_{
        let half=0.5*power;
        self.z.iter().enumerate().map(move|(i,v)|{
            let e=v.re*v.re+v.im*v.im;
            (i as f64*self.dx,if half!=1.0 {e.powf(half)} else {e})
        })
    }
    pub fn centre_of_gravity(&self,power:f64)->Option<f64>{
        let (mut s,mut sf)=(0.0,0.0);
        for (f,e) in self.energies(power) {s+=e;sf+=f*e}
        (s!=0.0).then(||sf/s)
    }
    pub fn central_moment(&self,moment:f64,power:f64)->Option<f64>{
        let mean=self.centre_of_gravity(power)?;
        let (mut s,mut sf)=(0.0,0.0);
        for (f,e) in self.energies(power) {s+=e;sf+=(f-mean).powf(moment)*e}
        Some(sf/s)
    }
    pub fn standard_deviation(&self,power:f64)->Option<f64>{self.central_moment(2.0,power).map(f64::sqrt)}
    pub fn skewness(&self,power:f64)->Option<f64>{
        let m2=self.central_moment(2.0,power).filter(|v|*v!=0.0)?;
        Some(self.central_moment(3.0,power)?/(m2*m2.sqrt()))
    }
    pub fn kurtosis(&self,power:f64)->Option<f64>{
        let m2=self.central_moment(2.0,power).filter(|v|*v!=0.0)?;
        Some(self.central_moment(4.0,power)?/(m2*m2)-3.0)
    }
}
