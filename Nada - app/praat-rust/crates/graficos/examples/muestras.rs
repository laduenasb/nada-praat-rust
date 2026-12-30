// Ejemplos para Graphics, Picture, Polygon (Paul Boersma). GPL-3.0-or-later.
use praat_graficos::{polygon::*,*};
use praat_objetos::clases::Polygon;
fn save(g:&Graphics,name:&str){
 let dir=std::path::Path::new("D:/Nada-pruebas/astra-graficos");
 let r=g.Graphics_inqViewport();
 std::fs::write(dir.join(format!("{name}.png")),g.Graphics_create_pngfile(120,r).unwrap()).unwrap();
 std::fs::write(dir.join(format!("{name}.eps")),g.Graphics_create_epsfile(600,r).unwrap()).unwrap();
 let mut file=b"PraatPicture0060".to_vec();
 file.extend(g.Graphics_writeRecordings().unwrap());
 std::fs::write(dir.join(format!("{name}.prapic")),file).unwrap();
}
fn title(g:&mut Graphics,s:&str){
 g.Graphics_setFontSize(15.);g.Graphics_setTextAlignment(H::Centre,V::Half);
 g.Graphics_setWindow(0.,1.,0.,1.).unwrap();g.Graphics_setColour([0.08,0.16,0.25]);g.Graphics_text(0.5,0.955,s)}
fn main(){
 let mut g=Picture::Picture_create().graphics;
 let mut tier=praat_objetos::clases::PitchTier::default();tier.xmax=1.;
 for(t,v)in [(0.15,130.),(0.35,250.),(0.7,180.),(0.9,240.)]{
 let mut point=praat_objetos::clases::RealPoint::default();point.number=t;point.value=v;tier.points.at.push(point)}
 tiers::PitchTier_draw(&tier,&mut g,0.,0.,0.,300.,true,"lines and speckles").unwrap();
 save(&g,"tier");
 let mut g=Picture::Picture_create().graphics;
 g.Graphics_setArrowSize(1.5);g.Graphics_setLineWidth(2.);
 g.Graphics_arrow(0.2,0.3,0.8,0.7);g.Graphics_doubleArrow(0.2,0.7,0.8,0.3);
 g.Graphics_roundedRectangle(0.1,0.9,0.1,0.85,6.);
 g.Graphics_setWindow(0.,1.5,0.,1.).unwrap();
 g.Graphics_arcArrow(0.75,0.58,0.19,25.,155.,1,1);
 g.Graphics_setWindow(0.,1.,0.,1.).unwrap();
 g.Graphics_rectangle_mm(0.5,0.5,25.,25.);
 g.Graphics_setBold(true);title(&mut g,"Flechas");save(&g,"flechas");
 let mut g=Picture::Picture_create().graphics;
 let m=Polygon{numberOfPoints:5,x:vec![1.,3.,5.,8.,9.],y:vec![1.,6.,4.,7.,2.],..Default::default()};
 Polygon_paint(&m,&mut g,[0.76,0.91,0.92],0.,10.,0.,8.).unwrap();
 g.Graphics_setColour([0.,0.35,0.4]);g.Graphics_setLineWidth(2.);
 Polygon_drawClosed(&m,&mut g,0.,10.,0.,8.).unwrap();
 Polygon_paintCircles(&m,&mut g,0.,10.,0.,8.,2.5).unwrap();
 g.Graphics_drawInnerBox();
 title(&mut g,r"##Polígono#    %%x%_1    %y^2    \al + \be    \sw \sh \ng");
 save(&g,"poligono");
 let mut g=Picture::Picture_create().graphics;
 let data:Vec<Vec<f64>>=(0..25).map(|i|(0..25).map(|j|{let r=((i as f64-12.).powi(2)+(j as f64-12.).powi(2))/36.;(-r).exp()*0.67}).collect()).collect();
 let z:Vec<_>=data.iter().map(Vec::as_slice).collect();
 let mut img=Picture::Picture_create().graphics;
 img.Graphics_setInner();img.Graphics_image(&z,0.,1.,0.,1.,0.,0.67).unwrap();img.Graphics_unsetInner();
 title(&mut img,"Imagen interpolada"); save(&img,"imagen");
 g.Graphics_setInner();g.Graphics_setWindow(-1.1,1.1,-0.05,1.2).unwrap();
 g.Graphics_surface(&data.concat(),0,25,25,25,0.,1.,0.,1.,0.,1.,0.,0.).unwrap();g.Graphics_unsetInner();
 title(&mut g,"Superficie de una matriz de 25 × 25");save(&g,"superficie");
 let mut g=Picture::Picture_create().graphics;
 g.Graphics_setInner();g.Graphics_setWindow(-1.05,1.05,-1.05,1.05).unwrap();
 for i in 1..=10{let t=i as f64/11.;g.Graphics_setColour([0.1,t*0.6,0.8-0.6*t]);g.Graphics_setLineWidth(2.);
 g.Graphics_contour(&z,-1.,1.,-1.,1.,t*0.67).unwrap();}
 g.Graphics_unsetInner();title(&mut g,"Curvas de nivel");save(&g,"contornos");
}

