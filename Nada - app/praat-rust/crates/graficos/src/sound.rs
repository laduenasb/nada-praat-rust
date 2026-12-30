// fon/Sound.cpp, Matrix.cpp, Function.cpp (C) 1992-2025 Paul Boersma. GPL-3.0-or-later.
use super::*;
use praat_objetos::clases::Sound;
pub fn Sound_draw(m:&Sound,g:&mut Graphics,mut a:f64,mut b:f64,mut min:f64,mut max:f64,garnish:bool,method:&str)->Res{
 let reverse=a>b;if reverse{std::mem::swap(&mut a,&mut b)}
 if a==b{a=m.xmin;b=m.xmax}
 let l=((a-m.x1)/m.dx).ceil().max(0.) as usize;
 let r=(((b-m.x1)/m.dx).floor()+1.).min(m.nx as f64) as usize;
 if l>=r{return Ok(())}
 let channels=m.ny as usize;
 if channels==0||channels>m.z.nrow||r>m.z.ncol||m.z.nrow.checked_mul(m.z.ncol)!=Some(m.z.cells.len()){return throw("Invalid sound")}
 if min==max{
 min=m.z[(1,l+1)];max=min;
 for j in 1..=channels{for &t in &m.z.row(j)[l..r]{if t<min{min=t}if t>max{max=t}}}
 if min==max{min-=1.;max+=1.}}
 let (x,X)=if reverse{(b,a)}else{(a,b)};
 let time=|i:usize|(i as f64).mul_add(m.dx,m.x1);
 let range=max-min;
 let below=|i:usize|(-((channels-i)as f64)).mul_add(range,min);
 let above=|i:usize|((i-1)as f64).mul_add(range,max);
 g.Graphics_setInner();
 let result=(||{
 for j in 1..=channels{
 g.Graphics_setWindow(x,X,below(j),above(j))?;
 let row=m.z.row(j);
 if method.contains("bars")||method.contains("Bars"){
 for i in l..r{
 let u=time(i);let y=row[i].min(max);let left=(-0.5f64).mul_add(m.dx,u).max(a);let right=0.5f64.mul_add(m.dx,u).min(b);
 g.Graphics_line(left,y,right,y);g.Graphics_line(left,y,left,min);g.Graphics_line(right,y,right,min)}
 }else if method.contains("poles")||method.contains("Poles"){
 for i in l..r{g.Graphics_line(time(i),0.,time(i),row[i])}
 }else if method.contains("speckles")||method.contains("Speckles"){
 for i in l..r{g.Graphics_speckle(time(i),row[i])}
 }else{g.Graphics_function(row,l+1,r,time(l),time(r-1))?}
 }
 g.Graphics_setWindow(x,X,min,max)?;
 if garnish&&channels==2{g.Graphics_line(a,0.5*(min+max),b,0.5*(min+max))}Ok(())})();
 g.Graphics_unsetInner();result?;
 if garnish{
 g.Graphics_drawInnerBox();g.Graphics_textBottom(true,"Time (s)");g.Graphics_marksBottom(2,true,true,false);
 g.Graphics_setWindow(a,b,below(1),max)?;
 let zero=min!=0.&&max!=0.&&(min>0.)!=(max>0.);
 for t in [min,max]{g.Graphics_markLeft(t,true,true,false,None)}
 if zero{g.Graphics_markLeft(0.,true,true,true,None)}
 if channels==2{g.Graphics_setWindow(x,X,min,above(channels))?;
 for t in [min,max]{g.Graphics_markRight(t,true,true,false,None)}
 if zero{g.Graphics_markRight(0.,true,true,true,None)}}
 }
 Ok(())}

