// fon/Matrix.cpp, Function.cpp, SampledXY.cpp (C) 1992-2025 Paul Boersma.
// GPL-3.0-or-later.
use super::*;
use praat_objetos::clases::Matrix;
pub fn Matrix_drawRows(m:&Matrix,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64,min:f64,max:f64)->Res{plot(m,g,[x,X,y,Y],min,max,Plot::Rows)}
pub fn Matrix_paintCells(m:&Matrix,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64,min:f64,max:f64)->Res{plot(m,g,[x,X,y,Y],min,max,Plot::Grid(false))}
pub fn Matrix_paintImage(m:&Matrix,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64,min:f64,max:f64)->Res{plot(m,g,[x,X,y,Y],min,max,Plot::Grid(true))}
enum Plot{Grid(bool),Rows,Single(f64),Contours,Surface(f64,f64)}
pub fn Matrix_drawOneContour(m:&Matrix,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64,height:f64)->Res{plot(m,g,[x,X,y,Y],0.,0.,Plot::Single(height))}
pub fn Matrix_drawContours(m:&Matrix,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64,min:f64,max:f64)->Res{plot(m,g,[x,X,y,Y],min,max,Plot::Contours)}
pub fn Matrix_paintSurface(m:&Matrix,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64,min:f64,max:f64,elevation:f64,azimuth:f64)->Res{plot(m,g,[x,X,y,Y],min,max,Plot::Surface(elevation,azimuth))}
fn plot(m:&Matrix,g:&mut Graphics,[mut x,mut X,mut y,mut Y]:Rect,mut min:f64,mut max:f64,kind:Plot)->Res{
 let surface=matches!(kind,Plot::Surface(..)|Plot::Rows|Plot::Grid(_));
 if x==X||surface&&x>X{x=m.xmin;X=m.xmax}
 if y==Y||surface&&y>Y{y=m.ymin;Y=m.ymax}
 if !surface&&(x==X||y==Y){return Ok(())}
 if matches!(kind,Plot::Rows)&&x>=X{return Ok(())}
 let w=[x,X,y,Y];
 if matches!(kind,Plot::Single(_)){if x>X{std::mem::swap(&mut x,&mut X)}if y>Y{std::mem::swap(&mut y,&mut Y)}}
 let margin=if matches!(kind,Plot::Grid(_)){
 if x>=X||y>=Y{return Ok(())}
 0.49999_f64}else{0.};
 let samples=|a:f64,b:f64,start:f64,step:f64,n:i64|(((a-start)/step).ceil().max(0.) as usize,(((b-start)/step).floor()+1.).min(n as f64) as usize);
 let (ix,jx)=samples((-margin).mul_add(m.dx,x),margin.mul_add(m.dx,X),m.x1,m.dx,m.nx);let(iy,jy)=samples((-margin).mul_add(m.dy,y),margin.mul_add(m.dy,Y),m.y1,m.dy,m.ny);
 if jx>m.z.ncol||jy>m.z.nrow||m.z.nrow.checked_mul(m.z.ncol)!=Some(m.z.cells.len()){return throw("Invalid Matrix")}
 let mut z=vec![];
 if ix<jx{for i in iy..jy{z.push(&m.z.row(i+1)[ix..jx])}}
 let a=(ix as f64).mul_add(m.dx,m.x1);let b=(jx as f64-1.).mul_add(m.dx,m.x1);
 let c=(iy as f64).mul_add(m.dy,m.y1);let d=(jy as f64-1.).mul_add(m.dy,m.y1);
 if max<=min&&!z.is_empty(){min=f64::MAX;max=f64::MIN;for row in &z{for &t in *row{if t<min{min=t}if t>max{max=t}}}}
 // Matrix_getWindowExtrema: un último índice 0 (ventana que acaba justo antes de la primera muestra) quiere decir «todas».
 if max<=min&&z.is_empty(){
 let cero=|b:f64,start:f64,step:f64|1.+((b-start)/step).floor()==0.;
 let j=if cero(X,m.x1,m.dx){m.nx as usize}else{jx};let k=if cero(Y,m.y1,m.dy){m.ny as usize}else{jy};
 if ix<j&&iy<k{min=f64::MAX;max=f64::MIN;for i in iy..k{for &t in &m.z.row(i+1)[ix..j]{if t<min{min=t}if t>max{max=t}}}}}
 if max<=min{min-=1.;max+=1.}
 g.Graphics_setInner();
 let result=(||{
 if matches!(kind,Plot::Rows){
 for i in iy..jy{
 g.Graphics_setWindow(x,X,(-((i-iy)as f64)).mul_add(max-min,min),((jy-1-i)as f64).mul_add(max-min,max))?;
 g.Graphics_function(m.z.row(i+1),ix+1,jx,a,b)?;
 }return Ok(())}
 if let Plot::Surface(el,az)=kind{g.Graphics_setWindow(-1.,1.,min,max)?;return g.Graphics_surface(&m.z.cells,iy*m.z.ncol+ix,m.z.ncol,z.len(),z.first().map_or(0,|r|r.len()),a,b,c,d,min,max,el,az)}
 g.Graphics_setWindow(w[0],w[1],w[2],w[3])?;
 if let Plot::Grid(smooth)=kind{
 let draw=if smooth{Graphics::Graphics_image}else{Graphics::Graphics_cellArray};
 draw(g,&z,(ix as f64-0.5).mul_add(m.dx,m.x1),(jx as f64-0.5).mul_add(m.dx,m.x1),
 (iy as f64-0.5).mul_add(m.dy,m.y1),(jy as f64-0.5).mul_add(m.dy,m.y1),min,max)?;
 }else if let Plot::Single(h)=kind{g.Graphics_contour(&z,a,b,c,d,h)?}else{
 let border:[f64;8]=std::array::from_fn(|i|min+(i+1) as f64*(max-min)/9.);
 g.Graphics_altitude(&z,a,b,c,d,8,&border)?}
 g.Graphics_rectangle(x,X,y,Y);Ok(())
 })();g.Graphics_unsetInner();result?;
 if matches!(kind,Plot::Rows)&&jy>iy+1{g.Graphics_setWindow(x,X,(iy as f64-0.5).mul_add(m.dy,m.y1),(jy as f64-0.5).mul_add(m.dy,m.y1))?}
 Ok(())}


