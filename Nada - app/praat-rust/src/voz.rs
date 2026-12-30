// SPDX-License-Identifier: GPL-3.0-or-later
// Código propio de la ventana: encadena las rutinas traducidas para medir un fragmento de audio completo.
use super::{Sound,sound_to_intensity,num::{sound_to_spectrum,Grid},pitch::{self,Settings},periodic::*,formant::{self,sound_to_formant_burg},
    point_process,shimmer,cepstrum::{sound_to_power_cepstrogram,CppsSettings,Fit}};
use serde_json::{json,Value};
use std::collections::HashMap;

pub const MAXIMUM:f64=60.0;

fn curve(g:&Grid,values:Vec<Option<f64>>)->Value{json!({"x1":g.x1,"dx":g.dx,"values":values})}
fn percent(v:&mut [f64],p:f64)->Option<f64>{if v.is_empty() {None} else {v.sort_by(f64::total_cmp);Some(super::num::quantile(v,p))}}

/// Cuerpo: canales f32 seguidos. Consulta: fs, channels, method (ac, cc, acf, ccf), floor, ceiling, formant.
pub fn handle(query:&str,body:&[u8])->Result<Vec<u8>,String>{
    let params:HashMap<_,_>=query.split('&').filter_map(|p|p.split_once('=')).collect();
    let num=|key:&str,label:&str,lo:f64,hi:f64|params.get(key).and_then(|n|n.parse::<f64>().ok()).filter(|n|(lo..=hi).contains(n))
        .ok_or_else(||format!("Revisa el campo «{label}»: debe estar entre {lo} y {hi}."));
    let fs=num("fs","Frecuencia de muestreo",3000.,384000.)?;
    let channels=num("channels","Canales",1.,32.)? as usize;
    let floor=num("floor","Altura mínima",30.,1000.)?;
    let ceiling=num("ceiling","Altura máxima",60.,3000.)?;
    let top=num("formant","Techo de formantes",1000.,20000.)?;
    if ceiling<=floor {return Err("La altura máxima debe superar a la mínima.".into())}
    if body.is_empty()||body.len()%(4*channels)!=0 {return Err("El fragmento de audio no es válido.".into())}
    let n=body.len()/(4*channels);
    if n as f64/fs>MAXIMUM+0.001 {return Err(format!("El fragmento supera {MAXIMUM} s."))}
    let samples:Vec<f64>=body.chunks_exact(4).map(|s|f32::from_le_bytes(s.try_into().unwrap()) as f64).collect();
    let z:Vec<_>=samples.chunks_exact(n).collect();
    let s=Sound::new(&z,fs)?;

    let method=*params.get("method").unwrap_or(&"acf");
    let filtered=matches!(method,"acf"|"ccf");
    let settings=Settings{floor,ceiling,..if filtered {Settings::filtered()} else {Settings::raw()}};
    let p=match method{
        "ac"=>pitch::raw_ac(&s,settings)?,
        "cc"=>pitch::raw_cc(&s,settings)?,
        "acf"=>pitch::filtered_ac(&s,settings,0.03)?,
        "ccf"=>pitch::filtered_cc(&s,settings,0.03)?,
        _=>return Err("Método de altura desconocido.".into())
    };
    let hz:Vec<Option<f64>>=(1..=p.frames.len() as isize).map(|i|Some(p.value(i)).filter(|v|v.is_finite())).collect();
    let mut voiced:Vec<f64>=hz.iter().flatten().copied().collect();
    let (count,total)=(voiced.len(),hz.len());

    let pulses=sound_pitch_to_point_process_cc(&s,&p)?;
    let q=point_process::Query{tmin:0.,tmax:0.,pmin:0.0001,pmax:0.02,maximum_period_factor:1.3};
    let tier=point_process_sound_to_amplitude_tier(&pulses,&s,q.pmin,q.pmax,q.maximum_period_factor).ok();   // en silencio no hay pulsos suficientes
    let a=shimmer::Query{pmin:q.pmin,pmax:q.pmax,maximum_amplitude_factor:1.6};

    // Un fragmento demasiado corto para una medida no debe anular las demás.
    let harmonicity=pitch::harmonicity_cc(&s,0.01,floor,0.1,1.0).ok();
    let hnr=harmonicity.as_ref().and_then(|h|{
        let v:Vec<f64>=h.values.iter().copied().filter(|v|*v> -200.0).collect();
        (!v.is_empty()).then(||v.iter().sum::<f64>()/v.len() as f64)
    });
    let f=sound_to_formant_burg(&s,&formant::Settings{ceiling:top,..Default::default()}).ok();
    let formants:Vec<Value>=(0..5).map(|k|{
        let Some(f)=&f else {return json!({"median":null,"bandwidth":null})};
        let mut v:Vec<f64>=f.frames.iter().filter_map(|x|x.get(k)).map(|x|x.frequency).collect();
        let mut b:Vec<f64>=f.frames.iter().filter_map(|x|x.get(k)).map(|x|x.bandwidth).collect();
        json!({"median":percent(&mut v,0.5),"bandwidth":percent(&mut b,0.5)})
    }).collect();
    let cepstrogram=sound_to_power_cepstrogram(&s,60.,0.002,5000.,50.).ok();
    let cpps=|fit|cepstrogram.as_ref().and_then(|c|c.cpps(&CppsSettings{fit,..Default::default()}).ok());
    let e=sound_to_spectrum(&s,true);
    let mean_intensity=sound_to_intensity(&s,floor,0.,true).ok().map(|v|curve(&Grid{xmin:0.,xmax:s.xmax,nx:v.values.len(),dx:v.dx,x1:v.x1},
        v.values.iter().map(|x|Some(*x).filter(|x|x.is_finite())).collect()));

    Ok(serde_json::to_vec(&json!({
        "duration":s.xmax,"method":method,"voiced":count,"frames":total,
        "pitch":curve(&p.grid,hz),
        "pitch_stats":{"median":percent(&mut voiced,0.5),"p10":percent(&mut voiced,0.1),"p90":percent(&mut voiced,0.9)},
        "intensity":mean_intensity,
        "harmonicity":harmonicity.as_ref().map(|h|curve(&h.grid,h.values.iter().map(|v|Some(*v).filter(|v|*v> -200.)).collect())),
        "hnr":hnr,
        "formants":f.as_ref().map(|f|json!({"x1":f.grid.x1,"dx":f.grid.dx,"frames":f.frames.iter().map(|x|x.iter().map(|y|[y.frequency,y.bandwidth]).collect::<Vec<_>>()).collect::<Vec<_>>()})),
        "formant_stats":formants,
        "pulses":pulses.times(),
        "amplitudes":tier.as_ref().map_or(&[][..],|t|t.points()),
        "jitter":{"local":pulses.jitter_local(&q),"local_absolute":pulses.jitter_local_absolute(&q),"rap":pulses.jitter_rap(&q),"ppq5":pulses.jitter_ppq5(&q),"ddp":pulses.jitter_ddp(&q)},
        "shimmer":tier.as_ref().map_or(json!({}),|t|json!({"local":t.shimmer_local(&a).value,"local_db":t.shimmer_local_db(&a).value,"apq3":t.shimmer_apq3(&a).value,
            "apq5":t.shimmer_apq5(&a).value,"apq11":t.shimmer_apq11(&a).value,"dda":t.shimmer_dda(&a).value})),
        "cpps":{"robust":cpps(Fit::TheilIncomplete),"exact":cpps(Fit::TheilComplete)},
        "spectrum":{"cog":e.centre_of_gravity(2.),"sd":e.standard_deviation(2.),"skew":e.skewness(2.),"kurt":e.kurtosis(2.)}
    })).unwrap())
}

#[cfg(test)]
mod tests{
    use super::*;
    fn body(n:usize,f:impl Fn(f64)->f64)->Vec<u8>{(0..n).flat_map(|i|(f(i as f64/16000.) as f32).to_le_bytes()).collect()}
    const Q:&str="fs=16000&channels=1&floor=75&ceiling=600&formant=5000&method=";
    #[test]fn measures_a_tone(){
        let b=body(16000,|t|(1..8).map(|k|(2.*std::f64::consts::PI*200.*k as f64*t).sin()/k as f64).sum::<f64>()*0.2);
        for m in ["ac","cc","acf","ccf"] {
            let v:Value=serde_json::from_slice(&handle(&format!("{Q}{m}"),&b).unwrap()).unwrap();
            assert!((v["pitch_stats"]["median"].as_f64().unwrap()-200.).abs()<0.1,"{m}");
            assert!((v["pulses"].as_array().unwrap().len() as i64-197).abs()<8);
            assert!(v["jitter"]["local"].as_f64().unwrap()<1e-3&&v["hnr"].as_f64().unwrap()>30.);
            assert!(v["cpps"]["robust"].is_f64());
        }
    }
    #[test]fn silence_and_bad_requests(){
        let v:Value=serde_json::from_slice(&handle(&format!("{Q}ac"),&body(16000,|_|0.)).unwrap()).unwrap();
        assert!(v["voiced"]==0&&v["jitter"]["local"].is_null()&&v["pitch_stats"]["median"].is_null()&&v["hnr"].is_null());
        assert!(handle(&format!("{Q}otro"),&body(16000,|_|0.)).is_err());
        assert!(handle(&format!("{Q}ac"),&[]).is_err()&&handle(&format!("{Q}ac"),&[0;6]).is_err());
        assert!(handle(&format!("{Q}ac"),&body(16000*61,|_|0.)).is_err());
        assert!(handle("fs=16000&channels=1&floor=600&ceiling=75&formant=5000",&body(16000,|_|0.)).is_err());
        let _=handle(&format!("{Q}ac"),&body(800,|_|0.));   // muy corto: error, no pánico
    }
}
