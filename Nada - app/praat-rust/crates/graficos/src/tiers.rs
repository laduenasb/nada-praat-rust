// Praat 7.0.04 fon/PointProcess.cpp, RealTier.cpp, AmplitudeTier.cpp,
// DurationTier.cpp, H1minusH2Tier.cpp, IntensityTier.cpp, PitchTier.cpp,
// SpectrumTier.cpp. (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.
use super::*;
use praat_objetos::clases::{RealTier,PointProcess,PitchTier,AmplitudeTier,IntensityTier,DurationTier,H1minusH2Tier,SpectrumTier};

pub fn PointProcess_draw(m:&PointProcess,g:&mut Graphics,mut a:f64,mut b:f64,garnish:bool)->Res{
 if b<=a{a=m.xmin;b=m.xmax}
 g.Graphics_setWindow(a,b,-1.,1.)?;
 if m.nt!=0{
 let times=m.t.get(..m.nt as usize).ok_or_else(||er("Invalid PointProcess"))?;
 let ty=g.Graphics_inqLineType();
 g.Graphics_setLineType(1);g.Graphics_setInner();
 for &t in times{if t>=a&&t<=b{g.Graphics_line(t,-1.,t,1.)}}
 g.Graphics_setLineType(ty);g.Graphics_unsetInner();}
 if garnish{g.Graphics_drawInnerBox();g.Graphics_textBottom(true,"Time (s)");g.Graphics_marksBottom(2,true,true,false)}
 Ok(())
}

pub fn RealTier_draw(m:&RealTier,g:&mut Graphics,a:f64,b:f64,min:f64,max:f64,garnish:bool,method:&str,quantity:Option<&str>)->Res{
 draw(m,g,a,b,min,max,garnish,method,quantity,"Time (s)")
}
fn draw(m:&RealTier,g:&mut Graphics,mut a:f64,mut b:f64,min:f64,max:f64,garnish:bool,method:&str,quantity:Option<&str>,unit:&str)->Res{
 if b<=a{a=m.xmin;b=m.xmax}
 let lines=method.contains("lines")||method.contains("Lines");
 let dots=method.contains("speckles")||method.contains("Speckles");
 let p=&m.points.at;
 let value=|t:f64|{
 let i=p.partition_point(|v|v.number<=t);
 if i==0{return p[0].value}
 let l=&p[i-1];
 if i==p.len(){return l.value}
 let r=&p[i];
 if t==r.number{r.value}else if l.number==r.number{0.5*(l.value+r.value)}else{l.value+(t-l.number)*(r.value-l.value)/(r.number-l.number)}
 };
 g.Graphics_setWindow(a,b,min,max)?;
 g.Graphics_setInner();
 let first=p.partition_point(|v|v.number<a);
 let end=p.partition_point(|v|v.number<=b);
 if !p.is_empty()&&first>=end&&lines{g.Graphics_line(a,value(a),b,value(b))}
 for i in first..end{
 let(t,f)=(p[i].number,p[i].value);
 if dots{g.Graphics_speckle(t,f)}
 if lines{
 if i==0{g.Graphics_line(a,f,t,f)}else if i==first{g.Graphics_line(t,f,a,value(a))}
 if i+1==p.len(){g.Graphics_line(t,f,b,f)}else if i+1==end{g.Graphics_line(t,f,b,value(b))}else{g.Graphics_line(t,f,p[i+1].number,p[i+1].value)}
 }}
 g.Graphics_unsetInner();
 if garnish{
 g.Graphics_drawInnerBox();g.Graphics_textBottom(true,unit);g.Graphics_marksBottom(2,true,true,false);g.Graphics_marksLeft(2,true,true,false);
 if let Some(s)=quantity{g.Graphics_textLeft(true,s)}}
 Ok(())
}
pub fn PitchTier_draw(m:&PitchTier,g:&mut Graphics,a:f64,b:f64,min:f64,max:f64,garnish:bool,method:&str)->Res{RealTier_draw(m,g,a,b,min,max,garnish,method,Some("Frequency (Hz)"))}
pub fn SpectrumTier_draw(m:&SpectrumTier,g:&mut Graphics,a:f64,b:f64,min:f64,max:f64,garnish:bool,method:&str)->Res{draw(m,g,a,b,min,max,garnish,method,Some("Power spectral density (dB)"),"Frequency (Hz)")}
pub fn IntensityTier_draw(m:&IntensityTier,g:&mut Graphics,a:f64,b:f64,min:f64,max:f64,method:&str,garnish:bool)->Res{RealTier_draw(m,g,a,b,min,max,garnish,method,Some("Intensity (dB)"))}
pub fn AmplitudeTier_draw(m:&AmplitudeTier,g:&mut Graphics,a:f64,b:f64,min:f64,max:f64,method:&str,garnish:bool)->Res{RealTier_draw(m,g,a,b,min,max,garnish,method,Some("Sound pressure (Pa)"))}
pub fn DurationTier_draw(m:&DurationTier,g:&mut Graphics,a:f64,b:f64,min:f64,max:f64,method:&str,garnish:bool)->Res{RealTier_draw(m,g,a,b,min,max,garnish,method,Some("Relative duration"))}
pub fn H1minusH2Tier_draw(m:&H1minusH2Tier,g:&mut Graphics,a:f64,b:f64,min:f64,max:f64,method:&str,garnish:bool)->Res{RealTier_draw(m,g,a,b,min,max,garnish,method,Some("H1-H2 (dB)"))}
