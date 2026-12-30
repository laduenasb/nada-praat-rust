// sys/Graphics_altitude.cpp (C) 1992-2005,2008,2011,2015-2020 Paul Boersma.
// GPL-3.0-or-later.
use super::*;
type Edge=(usize,usize,usize);
struct Tile<'a>{
 z:&'a [&'a [f64]],r1:usize,r2:usize,c1:usize,c2:usize,
 dx:f64,dy:f64,xoff:f64,yoff:f64,h:f64,
 seen:[[u8;50];50]
}
impl Tile<'_>{
 fn edge((r,c,o):Edge)->Edge{match o{3=>(r+1,c,1),2=>(r,c+1,4),_=>(r,c,o)}}
 fn empty(&self,e:Edge)->bool{
 let(r,c,o)=Self::edge(e);
 let next=if o==1{self.z[r][c+1]}else{self.z[r+1][c]};
 (self.z[r][c]<self.h)!=(next<self.h)&&self.seen[r-self.r1][c-self.c1]&o as u8==0}
 fn note(&mut self,e:Edge,forget:bool)->Point{
 let(r,c,o)=Self::edge(e);
 if forget{self.seen[r-self.r1][c-self.c1]|=o as u8}
 let z=self.z[r][c];let mut a=(c+1)as f64;let mut b=(r+1)as f64;
 if o==1{a+=(self.h-z)/(self.z[r][c+1]-z)}else{b+=(self.h-z)/(self.z[r+1][c]-z)}
 [a.mul_add(self.dx,self.xoff),b.mul_add(self.dy,self.yoff)]}
 fn makeContour(&mut self,g:&mut Graphics,start:Edge,closed:bool)->Res{
 if !self.empty(start){return Ok(())}
 let(mut r,mut c,mut o)=start;
 let mut points=vec![self.note(start,false)];
 loop{
 let step=if o&1==0{1}else{3};
 let mut found=false;
 for _ in 0..4{o=(o+step-1)%4+1;if self.empty((r,c,o)){found=true;break}}
 if !found||points.len()>=4902{return throw("Invalid contour")}
 let edge=match o{1=>r==self.r1,2=>c==self.c2-1,3=>r==self.r2-1,_=>c==self.c1};
 if closed&&edge{return throw("Closed contour reached edge")}
 if !edge{match o{1=>r-=1,2=>c+=1,3=>r+=1,_=>c-=1}o=(o+1)%4+1}
 points.push(self.note((r,c,o),true));
 if edge||(r,c,o)==start{break}
 }
 if closed{points.push(self.note(start,true))}
 g.apply(Op::Draw(Shape::Path(points,false,false)));Ok(())}
 fn smallAlt(&mut self,g:&mut Graphics)->Res{
 for c in self.c1..self.c2{self.makeContour(g,(self.r1,c,1),false)?}
 for r in self.r1..self.r2{self.makeContour(g,(r,self.c2-1,2),false)?}
 for c in (self.c1..self.c2).rev(){self.makeContour(g,(self.r2-1,c,3),false)?}
 for r in (self.r1..self.r2).rev(){self.makeContour(g,(r,self.c1,4),false)?}
 for r in self.r1+1..self.r2{for c in self.c1..self.c2{self.makeContour(g,(r,c,1),true)?}}
 for c in self.c1+1..self.c2{for r in self.r1..self.r2{self.makeContour(g,(r,c,4),true)?}}
 Ok(())}
}
impl Graphics{
 pub fn Graphics_contour(&mut self,z:&[&[f64]],a:f64,b:f64,c:f64,d:f64,height:f64)->Res{self.Graphics_altitude(z,a,b,c,d,1,&[height])}
 pub fn Graphics_altitude(&mut self,z:&[&[f64]],a:f64,b:f64,c:f64,d:f64,n:usize,borders:&[f64])->Res{
 let rows=z.len();let cols=z.first().map_or(0,|r|r.len());
 if rows<=1||cols<=1{return Ok(())}
 if n>borders.len()||z.iter().any(|r|r.len()!=cols){return throw("Invalid contour data")}
 let dx=(b-a)/(cols-1)as f64;let dy=(d-c)/(rows-1)as f64;
 for r1 in (0..rows-1).step_by(49){for c1 in (0..cols-1).step_by(49){
 for &h in &borders[..n]{Tile{z,r1,c1,r2:(r1+49).min(rows-1),c2:(c1+49).min(cols-1),dx,dy,xoff:a-dx,yoff:c-dy,h,seen:[[0;50];50]}.smallAlt(self)?}
 }}Ok(())}
}
