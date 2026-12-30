// sys/Graphics_image.cpp (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.
use super::*;
use std::fmt::Write;
#[derive(Clone,Debug)]
pub struct Grid{pub code:i32,pub r:Rect,pub min:f64,pub max:f64,pub nx:usize,pub ny:usize,pub z:Vec<f64>}
impl Graphics{
pub fn Graphics_cellArray(&mut self,z:&[&[f64]],a:f64,b:f64,c:f64,d:f64,min:f64,max:f64)->Res{self.grid(z,[a,b,c,d],min as f64,max as f64,118)}
pub fn Graphics_image(&mut self,z:&[&[f64]],a:f64,b:f64,c:f64,d:f64,min:f64,max:f64)->Res{self.grid(z,[a,b,c,d],min as f64,max as f64,154)}
pub fn Graphics_cellArray8(&mut self,z:&[&[u8]],a:f64,b:f64,c:f64,d:f64,min:u8,max:u8)->Res{self.grid(z,[a,b,c,d],min as f64,max as f64,153)}
pub fn Graphics_image8(&mut self,z:&[&[u8]],a:f64,b:f64,c:f64,d:f64,min:u8,max:u8)->Res{self.grid(z,[a,b,c,d],min as f64,max as f64,133)}
 fn grid<T:Copy+Into<f64>>(&mut self,z:&[&[T]],r:Rect,min:f64,max:f64,code:i32)->Res{
 let nx=z.first().map_or(0,|r|r.len());let ny=z.len();
 if nx==0||min==max{return Ok(())}
 if z.iter().any(|r|r.len()!=nx){return throw("Invalid image")}
 let z=z.iter().flat_map(|r|r.iter().map(|x|(*x).into())).collect();
 self.apply(Op::Draw(Shape::Grid(Grid{code,r,min,max,nx,ny,z})));Ok(())}
}
impl Grid{
 fn _autoSize(&self,g:&Graphics)->[i64;4]{
 let[a,b,c,d]=self.r;
 let[mut x,mut y]=g.Graphics_WCtoDC(a,c);let[mut u,mut v]=g.Graphics_WCtoDC(b,d);
 if g.top{std::mem::swap(&mut y,&mut v)}
 if a==b{let w=if c==d{self.nx as i64}else{(v.saturating_sub(y)as f64/self.ny as f64*self.nx as f64)as i64};
 x=x.saturating_sub(w/2);u=x.saturating_add(w)}
 if c==d{let h=if a==b{self.ny as i64}else{(u.saturating_sub(x)as f64/self.nx as f64*self.ny as f64)as i64};
 y=y.saturating_sub(h/2);v=y.saturating_add(h)}
 if g.top{std::mem::swap(&mut y,&mut v)}
 [x,u,y,v]}
 pub(super) fn paint_eps(&self, g: &Graphics, ps: &mut String, fotocopia: bool) -> Res {
    image_ps::paint_grey_eps(ps, g, self, self._autoSize(g), fotocopia)
 }
 pub(crate) fn paint(&self,g:&Graphics,dev:&mut output::Device)->Res{
 let [x,u,y,v]=self._autoSize(g);
 let [l,b]=g.Graphics_WCtoDC(g.w[0],g.w[2]);let [r,t]=g.Graphics_WCtoDC(g.w[1],g.w[3]);
 let (nx,ny)=(self.nx as i64,self.ny as i64);let smooth=matches!(self.code,133|154|163);
 let w=u.saturating_sub(x);let h=v.saturating_sub(y);
 let white=if g.top{255.}else{255.1f32 as f64};
 let scale=white/(self.max-self.min);let offset=self.min.mul_add(scale,white);
 let grey=|z:f64|(-scale).mul_add(z,offset)as u8;
 match dev{
 output::Device::PostScript(ps,_)=>{
 if self.code>=162{return throw("PostScript colour array has no byte plane")}
 writeln!(ps,"gsave newpath {l} {b} moveto {r} {b} lineto {r} {t} lineto {l} {t} lineto closepath clip\n{x} {y} translate {w} {h} scale").unwrap();
 let factor=|s:i64,n:i64|if smooth{(s as f64/n as f64/g.dpi*300.).ceil() as i64}else{1};
 let fx=factor(w,nx);let fy=factor(h,ny);
 if nx.checked_mul(fx).is_none()||ny.checked_mul(fy).is_none(){return throw("Image too large")}
 image_ps::prolog(ps,nx,ny,fx,fy);
 for row in self.z.chunks(39){for &z in row{write!(ps,"{:02x}",grey(z)).unwrap()}ps.push('\n')}
 ps.push_str("grestore\n")}
 output::Device::Screen(img)=>{
 if w<=0||h>=0{return Ok(())}
 let l=l.max(x).max(0);let r=r.min(u).min(img.w as i64);let t=t.max(v).max(0);let b=b.min(y).min(img.h as i64);
 let dx=w as f64/nx as f64;let dy=h as f64/ny as f64;
 if !smooth&&nx*ny<3000&&(dx>1.||dy< -1.){
 if self.code==162{return Ok(())} // GDI: NYI
 for j in 0..ny{
 let bottom=y.saturating_add((j as f64*dy) as i64);
 let top=bottom.saturating_add(dy as i64).saturating_sub(1);
 for i in 0..nx{
 let left=x.saturating_add((i as f64*dx) as i64);let right=x.saturating_add(((i+1)as f64*dx)as i64);
 let c=grey(self.z[(j*nx+i)as usize])as f64/255.;
 for yy in top.max(t)..bottom.min(b){for xx in left.max(l)..right.min(r){img.plot(xx,yy,[c;3],1.)}}
 }}return Ok(())}
 if self.code==162{return throw("Colour cell array has no byte plane")}
 for yy in t..b{
 let sy=ny as f64*(yy as f64-v as f64)/-(h as f64);
 let q=ny as f64+0.5-sy;let bw=q.ceil()-q;let tw=1.-bw;
 let top=(q.ceil()as i64-1).clamp(0,ny-1);let bot=(q.ceil()as i64-2).clamp(0,ny-1);
 let col=|i:i64|{let k=i.clamp(0,nx-1);tw.mul_add(self.z[(top*nx+k)as usize],bw*self.z[(bot*nx+k)as usize])};
 for xx in l..r{
 let sx=nx as f64*(xx as f64-x as f64)/w as f64;
 if self.code==163{
    let p=0.5+sx;let rw=p-p.floor();let i=p.floor()as i64;
    let colour=std::array::from_fn(|ch|{
        let col=|k:i64|{
            let k=k.clamp(0,nx-1);
            tw.mul_add(self.z[(top*nx+k)as usize*4+ch],bw*self.z[(bot*nx+k)as usize*4+ch])
        };
        let z=rw.mul_add(col(i),(1.-rw)*col(i-1));
        (z*255.)as u8 as f64/255.
    });
    img.plot(xx,yy,colour,1.);
    continue
 }
 let z=if smooth{let p=0.5+sx;let rw=p-p.floor();let i=p.floor()as i64;
 rw.mul_add(col(i),(1.-rw)*col(i-1))}else{self.z[((ny-1-sy as i64).max(0)*nx+(sx as i64).min(nx-1))as usize]};
 img.plot(xx,yy,[grey(z)as f64/255.;3],1.)}
 }}
 }Ok(())}
}

impl Graphics{
 pub fn Graphics_cellArray_colour(&mut self,z:&[&[[f64;4]]],a:f64,b:f64,c:f64,d:f64,min:f64,max:f64)->Res{
    self.colour_grid(z,[a,b,c,d],min,max,162)
 }
 pub fn Graphics_image_colour(&mut self,z:&[&[[f64;4]]],a:f64,b:f64,c:f64,d:f64,min:f64,max:f64)->Res{
    self.colour_grid(z,[a,b,c,d],min,max,163)
 }
 fn colour_grid(&mut self,z:&[&[[f64;4]]],r:Rect,min:f64,max:f64,code:i32)->Res{
    let nx=z.first().map_or(0,|row|row.len());
    let ny=z.len();
    if nx==0||min==max{return Ok(())}
    if z.iter().any(|row|row.len()!=nx){return throw("Invalid colour matrix")}
    let z=z.iter().flat_map(|row|row.iter().flatten().copied()).collect();
    self.apply(Op::Draw(Shape::Grid(Grid{code,r,min,max,nx,ny,z})));
    Ok(())
 }
 pub fn Graphics_imageFromFile(&mut self,path:&str,a:f64,b:f64,c:f64,d:f64){
    self.apply(Op::ImageFromFile([a,b,c,d],path.into()))
 }
 pub fn Graphics_imageFromFile_embedded(&mut self,path:&str,a:f64,b:f64,c:f64,d:f64)->Res{
    if path.to_ascii_lowercase().ends_with(".pdf"){return throw("Cannot embed PDF pictures. Use \"Insert picture from file...\" instead.")}
    if let Ok(grid)=load_pixels(path,[a,b,c,d]){self.apply(Op::Draw(Shape::Grid(grid)))}
    Ok(())
 }
}
impl Picture{
 pub fn GRAPHICS_InsertPictureFromFile(&mut self,path:&str,a:f64,b:f64,c:f64,d:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();g.Graphics_imageFromFile(path,a,b,c,d);g.Graphics_unsetInner()
 }
 pub fn GRAPHICS_InsertPictureFromFile_embedded(&mut self,path:&str,a:f64,b:f64,c:f64,d:f64)->Res{
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_imageFromFile_embedded(path,a,b,c,d)?;
    g.Graphics_unsetInner();Ok(())
 }
}
/// Los píxeles de un archivo de imagen, de abajo arriba: columnas, filas y [rojo, verde, azul, transparencia] de cada uno.
pub fn lee_pixeles(path:&str)->Res<(usize,usize,Vec<[f64;4]>)>{
    let g=load_pixels(path,[0.;4])?;
    Ok((g.nx,g.ny,g.z.chunks_exact(4).map(|p|[p[0],p[1],p[2],p[3]]).collect()))
}
// fon/Photo.cpp Photo_readFromImageFile (C) 2013-2026 Paul Boersma, rama GDI+.
#[cfg(not(windows))]
pub(crate) fn load_pixels(_: &str,_:Rect)->Res<Grid>{throw("GDI+ required")}
#[cfg(windows)]
pub(crate) fn load_pixels(path:&str,r:Rect)->Res<Grid>{
    use std::ffi::c_void;
    type Handle=*mut c_void;
    #[repr(C)]
    struct Input{version:u32,callback:Handle,background:i32,codecs:i32}
    #[link(name="gdiplus",kind="raw-dylib")]
    extern "system"{
        fn GdiplusStartup(token:*mut usize,input:*const Input,output:Handle)->i32;
        fn GdiplusShutdown(token:usize);
        fn GdipCreateBitmapFromFile(path:*const u16,image:*mut Handle)->i32;
        fn GdipDisposeImage(image:Handle)->i32;
        fn GdipGetImageWidth(image:Handle,x:*mut u32)->i32;
        fn GdipGetImageHeight(image:Handle,y:*mut u32)->i32;
        fn GdipBitmapGetPixel(image:Handle,x:i32,y:i32,value:*mut u32)->i32;
    }
    struct Guard(usize,Handle);
    impl Drop for Guard{fn drop(&mut self){unsafe{
        if !self.1.is_null(){GdipDisposeImage(self.1);}
        GdiplusShutdown(self.0)
    }}}
    const ERR:&str="Error reading PNG file.";
    if path.contains('\0'){return throw(ERR)}
    let name=path.encode_utf16().chain([0]).collect::<Vec<_>>();
    let input=Input{version:1,callback:std::ptr::null_mut(),background:0,codecs:0};
    let mut token=0;
    // Los punteros siguen vivos durante las llamadas. Se libera el bitmap antes de GDI+.
    unsafe{
        if GdiplusStartup(&mut token,&input,std::ptr::null_mut())!=0{return throw(ERR)}
        let mut guard=Guard(token,std::ptr::null_mut());
        let(mut w,mut h)=(0,0);
        if GdipCreateBitmapFromFile(name.as_ptr(),&mut guard.1)!=0||
           GdipGetImageWidth(guard.1,&mut w)!=0||GdipGetImageHeight(guard.1,&mut h)!=0||
           w==0||h==0||w>i32::MAX as u32||h>i32::MAX as u32{return throw(ERR)}
        let(nx,ny)=(w as usize,h as usize);
        let mut z=vec![];
        z.try_reserve_exact(nx.checked_mul(ny).and_then(|n|n.checked_mul(4)).ok_or_else(||er(ERR))?).map_err(|_|er(ERR))?;
        for y in (0..h as i32).rev(){for x in 0..w as i32{
            let mut argb=0;
            if GdipBitmapGetPixel(guard.1,x,y,&mut argb)!=0{return throw(ERR)}
            let [a,r,g,b]=argb.to_be_bytes().map(|x|x as f64/255.);
            z.extend([r,g,b,1.-a]);
        }}
        Ok(Grid{code:163,r,min:0.,max:1.,nx,ny,z})
    }
}
