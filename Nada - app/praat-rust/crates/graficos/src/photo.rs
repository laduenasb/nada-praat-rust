// fon/Photo.cpp (C) 2013-2026 Paul Boersma. GPL-3.0-or-later.
use super::*;
use praat_objetos::clases::Photo;
fn _Photo_cellArrayOrImage(m:&Photo,g:&mut Graphics,mut a:f64,mut b:f64,mut c:f64,mut d:f64,smooth:bool)->Res{
    if a>=b{a=m.xmin;b=m.xmax}
    if c>=d{c=m.ymin;d=m.ymax}
    let range=|lo:f64,hi:f64,x:f64,dx:f64,n:i64|{
        let l=((-0.49999f64).mul_add(dx,lo)-x)/dx;
        let r=(0.49999f64.mul_add(dx,hi)-x)/dx;
        l.ceil().max(0.)as usize..(r.floor()+1.).min(n as f64)as usize
    };
    let xs=range(a,b,m.x1,m.dx,m.nx);
    let ys=range(c,d,m.y1,m.dy,m.ny);
    if xs.is_empty()||ys.is_empty(){return throw("Empty Photo sample range")}
    if a>=b||c>=d{return Ok(())}
    g.Graphics_setWindow(a,b,c,d)?;
    let mut z=vec![];
    for j in ys.clone(){for i in xs.clone(){
        let mut cell=[0.;4];
        for (v,plane) in cell.iter_mut().zip([&m.d_red,&m.d_green,&m.d_blue,&m.d_transparency]){
            let p=plane.as_ref().ok_or_else(||er("Missing Photo channel"))?;
            let index=j.checked_mul(m.nx as usize).and_then(|k|k.checked_add(i)).ok_or_else(||er("Invalid Photo dimensions"))?;
            *v=*p.z.cells.get(index).ok_or_else(||er("Incomplete Photo channel"))?;
        }
        z.push(cell)
    }}
    let rows=z.chunks(xs.len()).collect::<Vec<_>>();
    let x=|i:usize|(i as f64-0.5).mul_add(m.dx,m.x1);
    let y=|i:usize|(i as f64-0.5).mul_add(m.dy,m.y1);
    let paint=if smooth{Graphics::Graphics_image_colour}else{Graphics::Graphics_cellArray_colour};
    paint(g,&rows,x(xs.start),x(xs.end),y(ys.start),y(ys.end),0.,1.)
}
pub fn Photo_paintCellsInside(m:&Photo,g:&mut Graphics,a:f64,b:f64,c:f64,d:f64)->Res{
    _Photo_cellArrayOrImage(m,g,a,b,c,d,false)
}
pub fn Photo_paintCells(m:&Photo,g:&mut Graphics,a:f64,b:f64,c:f64,d:f64)->Res{
    g.Graphics_setInner();
    let result=_Photo_cellArrayOrImage(m,g,a,b,c,d,false);
    g.Graphics_unsetInner();
    result
}
pub fn Photo_paintImageInside(m:&Photo,g:&mut Graphics,a:f64,b:f64,c:f64,d:f64)->Res{
    _Photo_cellArrayOrImage(m,g,a,b,c,d,true)
}
pub fn Photo_paintImage(m:&Photo,g:&mut Graphics,a:f64,b:f64,c:f64,d:f64)->Res{
    g.Graphics_setInner();
    let result=_Photo_cellArrayOrImage(m,g,a,b,c,d,true);
    g.Graphics_unsetInner();
    result
}
