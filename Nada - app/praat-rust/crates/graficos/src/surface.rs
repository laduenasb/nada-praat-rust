// sys/Graphics_surface.cpp (C) 1992-2005,2008,2011,2016-2019 Paul Boersma.
// GPL-3.0-or-later.
use super::*;
impl Graphics{
 pub fn Graphics_surface(&mut self,cells:&[f64],inicio:usize,paso:usize,rows:usize,cols:usize,x1:f64,x2:f64,y1:f64,y2:f64,min:f64,max:f64,_elevation:f64,_azimuth:f64)->Res{
 if rows<=1||cols<=1{return Ok(())}
 // Praat (Graphics_surface.cpp:45) limita ix por nrow: si nrow > ncol sigue leyendo las columnas vecinas de la matriz completa.
 // Solo más allá del final de la matriz es memoria ajena, y ahí se da un error.
 let z=|b:usize,a:usize|cells.get(inicio+b*paso+a).copied();
 let dx=(x2-x1)/(cols-1) as f64;let dy=(y2-y1)/(rows-1) as f64;
 let (up,sx,sy)=(0.3*(max-min),1./(x2-x1),1./(y2-y1));
 for sum in (4..=cols+rows).rev(){
 for iy in 2.max(sum.saturating_sub(rows))..=rows.min(sum-2){
 let i=sum-iy-1;let j=iy-1;
 let mut x=[0.;5];let mut y=[0.;5];let mut total=0.;
 for(k,(a,b))in [(i,j),(i,j-1),(i-1,j-1),(i-1,j)].into_iter().enumerate(){
 let Some(w)=z(b,a)else{return throw("Graphics_surface: column out of bounds")};let u=(a as f64).mul_add(dx,x1)-x1;let v=(b as f64).mul_add(dy,y1)-y1;
 x[k]=u.mul_add(sx,-v*sy);y[k]=up.mul_add(u.mul_add(sx,v*sy),w);total+=w}
 self.Graphics_setGrey((0.25*total-min)/(max-min));self.Graphics_fillArea(4,&x,&y)?;
 self.Graphics_setGrey(0.);x[4]=x[0];y[4]=y[0];self.Graphics_polyline(5,&x,&y)?;
 }}Ok(())}
}
