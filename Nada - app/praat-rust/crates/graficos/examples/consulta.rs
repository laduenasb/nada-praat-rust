// Contraste de sys/praat_picture.cpp (Paul Boersma). GPL-3.0-or-later.
#![allow(non_snake_case)]
use praat_graficos::*;
use std::io::{stdin,BufRead};
fn main(){
 for line in stdin().lock().lines(){
 let l=line.unwrap();let mut cols=l.split('\t');
 let mut p=Picture::Picture_create();
 if let Some(r)=l.strip_prefix("photo\t"){
 use praat_objetos::clases::{Matrix,Photo};
 let mut seq=r.split_whitespace().map(|s|s.parse::<f64>().unwrap());
 let [i,rows,cols,a,b,c,d]=std::array::from_fn(|_|seq.next().unwrap());
 let mut m=Photo::default();
 m.nx=cols as i64;m.ny=rows as i64;m.xmin=0.5;m.xmax=cols+0.5;m.ymin=0.5;m.ymax=rows+0.5;
 m.dx=1.;m.dy=1.;m.x1=1.;m.y1=1.;
 let plane=|k|{let mut z=Matrix::default();z.base=m.base.clone();
 z.z.nrow=m.ny as usize;z.z.ncol=m.nx as usize;
 z.z.cells=(0..m.nx*m.ny).map(|i|match k{0=>(i%m.nx+1)as f64/10.,1=>(i/m.nx+1)as f64/10.,2=>0.5,_=>0.}).collect();
 Some(Box::new(z))};
 [m.d_red,m.d_green,m.d_blue,m.d_transparency]=[0,1,2,3].map(plane);
 let draw=if i==0.{photo::Photo_paintImage}else{photo::Photo_paintCells};
 draw(&m,p.praat_picture_open(),a,b,c,d).unwrap();
 for x in p.graphics.Graphics_inqWindow(){print!("{x} ")}
 for x in [p.GRAPHICS_HorizontalMmToWorldCoordinates(1.),p.GRAPHICS_VerticalMmToWorldCoordinates(1.),p.GRAPHICS_HorizontalWorldCoordinatesToMm(1.),p.GRAPHICS_VerticalWorldCoordinatesToMm(1.),p.GRAPHICS_TextWidth_mm("xy"),p.GRAPHICS_TextWidth_worldCoordinates("xy"),p.GRAPHICS_PostScriptTextWidth_mm(false,"xy"),p.GRAPHICS_PostScriptTextWidth_worldCoordinates(true,"xy")]{print!("{} ",x.unwrap())}
 println!();continue}
 if let Some(r)=l.strip_prefix("picture\t"){
 let mut seq=r.split_whitespace().map(|s|s.parse::<f64>().unwrap());
 let [i,size,a,b,c,d]=std::array::from_fn(|_|seq.next().unwrap());
 p.GRAPHICS_Erase_all();p.GRAPHICS_Font_size(size);
 p.GRAPHICS_SelectOuterViewport(0.,6.,0.,4.).unwrap();
 p.GRAPHICS_Axes(a,b,c,d).unwrap();
 match i as usize{
 0=>p.GRAPHICS_DrawLine(1.,2.,3.,4.),
 1=>p.GRAPHICS_DrawArrow(1.,2.,3.,4.),
 2=>p.GRAPHICS_DrawDoubleArrow(1.,2.,3.,4.),
 3=>p.GRAPHICS_DrawRectangle(1.,2.,3.,4.),
 4=>p.GRAPHICS_PaintRectangle([0.865,0.034,0.026],2.,3.,4.,5.),
 5=>p.GRAPHICS_DrawRoundedRectangle(1.,2.,3.,4.,5.),
 6=>p.GRAPHICS_PaintRoundedRectangle([0.865,0.034,0.026],2.,3.,4.,5.,6.),
 7=>p.GRAPHICS_DrawArc(1.,2.,3.,4.,5.),
 8=>p.GRAPHICS_DrawEllipse(1.,2.,3.,4.),
 9=>p.GRAPHICS_PaintEllipse([0.865,0.034,0.026],2.,3.,4.,5.),
 10=>p.GRAPHICS_DrawCircle(1.,2.,3.),
 11=>p.GRAPHICS_PaintCircle([0.865,0.034,0.026],2.,3.,4.),
 12=>p.GRAPHICS_DrawCircle_mm(1.,2.,3.),
 13=>p.GRAPHICS_PaintCircle_mm([0.865,0.034,0.026],2.,3.,4.),
 14=>p.GRAPHICS_DrawInnerBox(),
 15=>p.GRAPHICS_DrawFunction(0.,0.,40,|_,x|Ok(x*x)).unwrap(),
 16=>p.GRAPHICS_Text(1.,H::Left,1.,V::Half,"xy"),
 17=>p.GRAPHICS_ViewportText(H::Centre,V::Top,45.,"xy"),
 18=>p.GRAPHICS_TextLeft(true,"xy"),
 19=>p.GRAPHICS_MarksLeft(3,true,true,true).unwrap(),
 20=>p.GRAPHICS_MarksLeftEvery(1.,2.,true,true,true).unwrap(),
 21=>p.GRAPHICS_LogarithmicMarksLeft(9,true,true,true).unwrap(),
 22=>p.GRAPHICS_OneMarkLeft(0.,true,true,true,"xy").unwrap(),
 23=>p.GRAPHICS_OneLogarithmicMarkLeft(1.,true,true,true,"xy").unwrap(),
 24=>p.GRAPHICS_TextRight(true,"xy"),
 25=>p.GRAPHICS_MarksRight(3,true,true,true).unwrap(),
 26=>p.GRAPHICS_MarksRightEvery(1.,2.,true,true,true).unwrap(),
 27=>p.GRAPHICS_LogarithmicMarksRight(9,true,true,true).unwrap(),
 28=>p.GRAPHICS_OneMarkRight(0.,true,true,true,"xy").unwrap(),
 29=>p.GRAPHICS_OneLogarithmicMarkRight(1.,true,true,true,"xy").unwrap(),
 30=>p.GRAPHICS_TextTop(true,"xy"),
 31=>p.GRAPHICS_MarksTop(3,true,true,true).unwrap(),
 32=>p.GRAPHICS_MarksTopEvery(1.,2.,true,true,true).unwrap(),
 33=>p.GRAPHICS_LogarithmicMarksTop(9,true,true,true).unwrap(),
 34=>p.GRAPHICS_OneMarkTop(0.,true,true,true,"xy").unwrap(),
 35=>p.GRAPHICS_OneLogarithmicMarkTop(1.,true,true,true,"xy").unwrap(),
 36=>p.GRAPHICS_TextBottom(true,"xy"),
 37=>p.GRAPHICS_MarksBottom(3,true,true,true).unwrap(),
 38=>p.GRAPHICS_MarksBottomEvery(1.,2.,true,true,true).unwrap(),
 39=>p.GRAPHICS_LogarithmicMarksBottom(9,true,true,true).unwrap(),
 40=>p.GRAPHICS_OneMarkBottom(0.,true,true,true,"xy").unwrap(),
 41=>p.GRAPHICS_OneLogarithmicMarkBottom(1.,true,true,true,"xy").unwrap(),
 42=>p.GRAPHICS_TextSpecial(0.,H::Left,1.,V::Half,Font::Courier,9.,"3;4","xy"),
 43=>p.GRAPHICS_RectangleText_MaximalFit(-1.,1.,H::Centre,0.1,0.5,-1.,1.,V::Top,0.18,0.25,"xy"),
 44=>p.GRAPHICS_RectangleText_WrapAndTruncate(-1.,1.,H::Right,-1.,1.,V::Bottom,"hello world"),
 _=>unreachable!()}
 for line in p.GRAPHICS_Picture_settings_report().lines(){
 if let Ok(x)=line.split_once(": ").unwrap().1.split_whitespace().next().unwrap().parse::<f64>(){print!("{x} ")}
 }
 for x in [p.GRAPHICS_HorizontalMmToWorldCoordinates(1.),p.GRAPHICS_VerticalMmToWorldCoordinates(1.),p.GRAPHICS_HorizontalWorldCoordinatesToMm(1.),p.GRAPHICS_VerticalWorldCoordinatesToMm(1.),p.GRAPHICS_TextWidth_mm("xy"),p.GRAPHICS_TextWidth_worldCoordinates("xy"),p.GRAPHICS_PostScriptTextWidth_mm(false,"xy"),p.GRAPHICS_PostScriptTextWidth_worldCoordinates(true,"xy")]{print!("{} ",x.unwrap())}
 println!();continue}

 if let Some(r)=l.strip_prefix("vector\t"){
 let(method,row)=r.split_once('\t').unwrap();
 let mut seq=row.split_whitespace().map(|s|s.parse::<f64>().unwrap());
 let [k,garnish,a,b,min,max]=std::array::from_fn(|_|seq.next().unwrap());
 let g=&mut p.graphics;
 let mut m=praat_objetos::clases::Vector::default();
 m.xmin=0.5;m.xmax=16.5;m.x1=1.;m.dx=1.;m.nx=16;m.ny=1;
 m.z.nrow=1;m.z.ncol=16;m.z.cells=(1..=16).map(|i|k*(i-8)as f64).collect();
 if method=="excitation"{vector::Excitation_draw(&praat_objetos::clases::Excitation{base:m},g,a,b,min,max,garnish!=0.).unwrap()}
 else{vector::Ltas_draw(&praat_objetos::clases::Ltas{base:m},g,a,b,min,max,garnish!=0.,method).unwrap()}
 g.Graphics_setInner();
 println!("{} {} {} {}",g.Graphics_dxMMtoWC(1.),g.Graphics_dyMMtoWC(1.),g.Graphics_dxWCtoMM(1.),g.Graphics_dyWCtoMM(1.));continue}
 if let Some(r)=l.strip_prefix("tiers\t"){
 use praat_objetos::clases::{PointProcess,PitchTier,RealPoint};
 let(method,row)=r.split_once('\t').unwrap();
 let mut seq=row.split_whitespace().map(|s|s.parse::<f64>().unwrap());
 let [pitch,empty,garnish,a,b]=std::array::from_fn(|_|seq.next().unwrap());
 let g=&mut p.graphics;
 if pitch==1.{
 let mut m=PitchTier::default();m.xmax=1.;
 if empty==0.{for(t,v)in [(0.25,150.),(0.75,300.)]{let mut pt=RealPoint::default();pt.number=t;pt.value=v;m.points.at.push(pt)}}
 tiers::PitchTier_draw(&m,g,a,b,0.,500.,garnish!=0.,method).unwrap()
 }else{
 let mut m=PointProcess::default();m.xmax=1.;
 if empty==0.{m.nt=2;m.t=vec![0.25,0.75]}
 tiers::PointProcess_draw(&m,g,a,b,garnish!=0.).unwrap()}
 g.Graphics_setInner();
 println!("{} {} {} {}",g.Graphics_dxMMtoWC(1.),g.Graphics_dyMMtoWC(1.),g.Graphics_dxWCtoMM(1.),g.Graphics_dyWCtoMM(1.));continue}
 if let Some(r)=l.strip_prefix("sound\t"){
 let(method,row)=r.split_once('\t').unwrap();
 let mut seq=row.split_whitespace().map(|s|s.parse::<f64>().unwrap());
 let [channels,garnish,x,X,y,Y]=std::array::from_fn(|_|seq.next().unwrap());
 let mut m=praat_objetos::clases::Sound::default();
 m.xmax=1.;m.nx=16;m.ny=channels as i64;m.x1=1./32.;m.dx=1./16.;
 m.z.nrow=channels as usize;m.z.ncol=16;
 for a in 1..=m.ny{for b in 1..=m.nx{m.z.cells.push((a*(b-8))as f64)}}
 let g=&mut p.graphics;
 sound::Sound_draw(&m,g,x,X,y,Y,garnish!=0.,method).unwrap();
 g.Graphics_setInner();
 println!("{} {} {} {}",g.Graphics_dxMMtoWC(1.),g.Graphics_dyMMtoWC(1.),g.Graphics_dxWCtoMM(1.),g.Graphics_dyWCtoMM(1.));continue}
 if let Some(r)=l.strip_prefix("patrones\t"){
 let mut seq=r.split_whitespace().map(|s|s.parse::<f64>().unwrap());
 let [pattern,k,garnish,x,X,y,Y]=std::array::from_fn(|_|seq.next().unwrap());
 let mut m=praat_objetos::clases::PatternList::default();
 m.xmin=1.;m.ymin=1.;m.xmax=8.;m.ymax=4.;m.nx=8;m.ny=4;m.x1=1.;m.y1=1.;m.dx=1.;m.dy=1.;
 m.z.nrow=4;m.z.ncol=8;
 for a in 1..=m.ny{for b in 1..=m.nx{m.z.cells.push(k*(a-b)as f64)}}
 let g=&mut p.graphics;
 datos::PatternList_draw(&m,g,pattern as i64,x,X,y,Y,garnish!=0.).unwrap();
 g.Graphics_setInner();
 println!("{} {} {} {}",g.Graphics_dxMMtoWC(1.),g.Graphics_dyMMtoWC(1.),g.Graphics_dxWCtoMM(1.),g.Graphics_dyWCtoMM(1.));continue}
 if let Some(r)=l.strip_prefix("matrix\t"){
 use praat_graficos::matrix::*;
 let mut seq=r.split_whitespace().map(|s|s.parse::<f64>().unwrap());
 let [i,n,k,x,X,y,Y]=std::array::from_fn(|_|seq.next().unwrap());
 let mut m=praat_objetos::clases::Matrix::default();
 m.xmin=0.5;m.ymin=0.5;m.xmax=n+0.5;m.ymax=n+0.5;m.nx=n as i64;m.ny=m.nx;m.x1=1.;m.y1=1.;m.dx=1.;m.dy=1.;
 m.z.nrow=n as usize;m.z.ncol=n as usize;
 for a in 1..=m.ny{for b in 1..=m.nx{m.z.cells.push(k*(a-b)as f64)}}
 let g=&mut p.graphics;
 match i as i32{0=>Matrix_drawOneContour(&m,g,x,X,y,Y,0.5),1=>Matrix_drawContours(&m,g,x,X,y,Y,0.,0.),3=>Matrix_drawRows(&m,g,x,X,y,Y,0.,0.),4=>Matrix_paintCells(&m,g,x,X,y,Y,0.,0.),5=>Matrix_paintImage(&m,g,x,X,y,Y,0.,0.),_=>Matrix_paintSurface(&m,g,x,X,y,Y,0.,0.,30.,45.)}.unwrap();
 g.Graphics_setInner();
 println!("{} {} {} {}",g.Graphics_dxMMtoWC(1.),g.Graphics_dyMMtoWC(1.),g.Graphics_dxWCtoMM(1.),g.Graphics_dyWCtoMM(1.));continue}
 if let Some(r)=l.strip_prefix("conexion\t"){
 use praat_objetos::clases::Polygon;
 let mut n=r.split_whitespace().map(|s|s.parse::<f64>().unwrap());
 let [x,X,y,Y,arrow,len]=std::array::from_fn(|_|n.next().unwrap());
 let a=Polygon{numberOfPoints:3,x:vec![0.,50.,20.],y:vec![0.,10.,80.],..Default::default()};
 let b=Polygon{numberOfPoints:4,x:vec![1.,2.,3.,4.],y:vec![1.,1.,2.,2.],..Default::default()};
 let g=&mut p.graphics;
 polygon::Polygons_drawConnection(&a,&b,g,x,X,y,Y,arrow!=0.,len).unwrap();
 g.Graphics_setInner();
 println!("{} {} {} {}",g.Graphics_dxMMtoWC(1.),g.Graphics_dyMMtoWC(1.),g.Graphics_dxWCtoMM(1.),g.Graphics_dyWCtoMM(1.));continue}
 if let Some(r)=l.strip_prefix("poly\t"){
 use praat_graficos::polygon::*;
 let mut n=r.split_whitespace().map(|s|s.parse::<f64>().unwrap());
 let [i,a,b,c,d,e,f,x,X,y,Y]=std::array::from_fn(|_|n.next().unwrap());
 let m=praat_objetos::clases::Polygon{numberOfPoints:3,x:vec![a,b,c],y:vec![d,e,f],..Default::default()};
 let g=&mut p.graphics;
 match i as i32{0=>Polygon_draw(&m,g,x,X,y,Y),1=>Polygon_drawClosed(&m,g,x,X,y,Y),2=>Polygon_paint(&m,g,[1.,0.,0.],x,X,y,Y),3=>Polygon_drawCircles(&m,g,x,X,y,Y,3.),_=>Polygon_paintCircles(&m,g,x,X,y,Y,3.)}.unwrap();
 g.Graphics_setInner();
 println!("{} {} {} {}",g.Graphics_dxMMtoWC(1.),g.Graphics_dyMMtoWC(1.),g.Graphics_dxWCtoMM(1.),g.Graphics_dyWCtoMM(1.));continue}
 if let Some(r)=l.strip_prefix("texto\t").or_else(||l.strip_prefix("pantalla\t")){
 let mut row=r.split('\t');let g=&mut p.graphics;
 g.Graphics_setFont(match row.next().unwrap(){"Times"=>Font::Times,"Helvetica"=>Font::Helvetica,"Palatino"=>Font::Palatino,_=>Font::Courier});
 g.Graphics_setFontSize(row.next().unwrap().parse().unwrap());g.Graphics_setInner();
 let s=row.next().unwrap();
 if l.starts_with("pantalla"){let w=g.Graphics_textWidth(s).unwrap();println!("{} {}",g.Graphics_dxWCtoMM(w),w);continue}
 println!("{} {} {} {}",g.Graphics_textWidth_ps_mm(s,false),g.Graphics_textWidth_ps(s,false),g.Graphics_textWidth_ps_mm(s,true),g.Graphics_textWidth_ps(s,true));continue}
 let mut numbers=cols.next().unwrap().split_whitespace().map(|s|s.parse::<f64>().unwrap());
 let [s,a,b,c,d,x,X,y,Y,t]=std::array::from_fn(|_|numbers.next().unwrap());
 p.GRAPHICS_Font_size(s);
 p.select(a,b,c,d,cols.next()==Some("inner")).unwrap();
 let g=p.praat_picture_open();
 g.Graphics_setWindow(x,X,y,Y).unwrap();g.Graphics_setInner();
 println!("{} {} {} {}",g.Graphics_dxMMtoWC(t),g.Graphics_dyMMtoWC(t),g.Graphics_dxWCtoMM(t),g.Graphics_dyWCtoMM(t));
 }}


