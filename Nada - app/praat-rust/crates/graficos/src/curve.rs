// sys/Graphics_linesAndAreas.cpp (C) 1992-2025 Paul Boersma, 2013 Tom Naughton.
// GPL-3.0-or-later.
use super::*;
impl Graphics{
 /// Índices desde 1 sobre una fila sin elemento ficticio.
 pub fn Graphics_function(&mut self,y:&[f64],i:usize,j:usize,a:f64,b:f64)->Res{
 if j as i64<=i as i64{return Ok(())} // los índices negativos de C++ llegan aquí dados la vuelta
 if i==0||j>y.len(){return throw("Invalid sample range")}
 self.apply(Op::Draw(Shape::Function(y[i-1..j].to_vec(),a,b)));Ok(())}
 pub(crate) fn Graphics_function_(&self,y:&[f64],a:f64,b:f64)->Vec<Point>{
 let n=y.len();let mut result:Vec<Point>=vec![];
 if n<=1||self.scale[0]==0.{return result}
 let dx=(b-a)/(n-1) as f64;let offset=self.device(a-dx,0.)[0];let scale=dx*self.scale[0];
 let xd=|i:usize|(i as f64).mul_add(scale,offset);
 let x1=xd(1) as i64;let x2=xd(n) as i64;
 let pixels=x2.saturating_sub(x1).saturating_add(1);
 let low=self.Graphics_WCtoDC(0.,self.w[2])[1];let high=self.Graphics_WCtoDC(0.,self.w[3])[1];
 let clip=|v:f64|{let q=self.Graphics_WCtoDC(0.,v)[1];(if self.top{q.min(low).max(high)}else{q.max(low).min(high)})as f64};
 if pixels<=0{return result}
 if n as i64>pixels.saturating_mul(2){
 let mut last=0.;
 for i in 0..pixels{
 let index=|i:i64|((1.+i as f64/scale)as usize).clamp(1,n)-1;
 let l=index(i);let r=index(i+1);
 let(mut min,mut max)=(y[l],y[l]);for &t in &y[l..=r]{if t>max{max=t}else if t<min{min=t}}
 let(lo,hi)=(clip(min),clip(max));let x=(x1+i)as f64;
 let prev=result.last().map(|p|p[1]);
 if prev==Some(lo){result.push([x,hi])}else if prev==Some(hi){result.push([x,lo])}
 else if if i==0{y[l]<y[r]}else{min>last}{result.extend([[x,lo],[x,hi]])}else{result.extend([[x,hi],[x,lo]])}
 last=min}
 }else{for (i,&v) in y.iter().enumerate(){result.push([xd(i+1),clip(v)])}}
 result}
}
