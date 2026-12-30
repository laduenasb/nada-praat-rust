# aplica las correcciones a una copia de interprete.js; cada una tiene su mando en MD para poder quitarla
s=open('interprete-original.js',encoding='utf8').read()
def r(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a[:80]); s=s.replace(a,b)
r("const suave=z=>z*z*(3-2*z);","""/* Medido en 14 h de canto (111 vídeos de AUTRIM, 11 intérpretes); ajustado con seis y comprobado con los otros cinco. 0 = como antes.
   sube: al subir la voz va casi a su velocidad máxima; al bajar se toma su tiempo (11 de 11 intérpretes). llega: cents que falta o sobra según por dónde se llega.
   quieto: la nota larga con tala ligero descansa más. firme: Sa y Pa se mueven menos que las demás. kan: el roce prefiere la vecina más cercana.
   alto: parte de las primeras notas de frase que se toman desde arriba. pasa: a veces se sobrepasa la nota y se vuelve. hunde: la fuerza cede entre nota y nota. cae: la frase a veces se suelta hacia la vecina grave. andolan: hondura total, en cents. recto: parte de las carreras de voz y flauta sin gamak. silaba: notas largas con tala que se vuelven a articular (antes .75). toque: quiebros dentro de la nota con tala lento (antes .75). corta: pasos con tala separados por una sílaba (antes .92; medido: el 29 % de las notas llega ligada, Nāda el 15). hondo: entradas con tala desde dos notas más abajo. entra: cuánto dura la subida de entrada (medido: 200 ms; Nāda 310). comba: la nota no es recta, se curva unos cents por dentro (en cents; el sintetizador ya pone un temblor aparte). */
const MD={sube:1,llega:1,quieto:1,firme:.45,kan:0,alto:.5,roce:.5,pasa:.3,hunde:.5,cae:.35,andolan:0,recto:.6,silaba:.35,toque:.3,corta:.5,hondo:.5,entra:.65,comba:0};
const suave=z=>z*z*(3-2*z);""")
# 1 llegada
r("c+=pr.s<n.s?-3:3;","c+=(pr.s<n.s?-1:1)*(MD.llega||3);")
# 2 subidas
r("*(o.libre?GK.liga:GK.ligaT),hueco*(o.libre?GK.tope:GK.topeT));","*(o.libre?GK.liga:GK.ligaT),hueco*(o.libre?GK.tope:GK.topeT));if(MD.sube&&!sitar&&!rap&&!ligado&&!K.length&&!cortado&&c>cur())G=Math.min(G,Math.max(.09+.000087*D,(o.libre?.15+.00033*D:.11+.0002*D)*Math.exp(1*gz())*(R.meend>1.2?1.2:1)));")
# 3 roces: vecina más cercana, y primera nota
r("(pr?.8:.5)","(pr?.8:MD.alto??.5)") if s.count("(pr?.8:.5)") else r(":pr?.8:.5)",":pr?(MD.roce||.8):MD.alto)")
r("const k=de(ar);K.push(","const k=rnd()<MD.kan?ar.reduce((a,b)=>Math.abs(b)<Math.abs(a)?b:a):de(ar);K.push(")
# 4 quietud
r("(vee?.25:sitar?.5:1)*((n.r==='sam'||n.z&&n.r==='tihai')?.4:1)))","(vee?.25:sitar?.5:1)*QU*((n.r==='sam'||n.z&&n.r==='tihai')?.4:1)))")
r("let u=P[P.length-1][0];const libre=x0+d-u;","let u=P[P.length-1][0];const libre=x0+d-u,QU=sitar?1:(MD.firme&&(g===0||g===7)?MD.firme:1)*(MD.quieto&&!o.libre?(o.ligero?.6:.9):1);")
r("*(vee?.2:sitar?.6:1)*","*(vee?.2:sitar?.6:1)*QU*")
# 5 sobrepaso
r("const y=c+(pr&&pr.s>n.s?1:-1)*rnd.r(12,34)","const pa=pr&&rnd()<MD.pasa,y=c+(pr&&pr.s>n.s?1:-1)*(pa?-rnd.r(26,48):rnd.r(12,34))")
r("&&d>.5&&rnd()<(o.libre?GK.posada:.78)","&&d>.5&&rnd()<(MD.sube&&pr&&pr.s<n.s?MD.pasa:o.libre?GK.posada:.78)")
r("const pa=pr&&rnd()<MD.pasa","const pa=pr&&(MD.sube&&pr.s<n.s||rnd()<MD.pasa)")
# 6 hundimiento de la fuerza entre notas
r("ax(x0,v*(rap?.8:flauta?rnd.r(.62,.85):.88))","ax(x0,v*(rap?.8:flauta?rnd.r(.62,.85):.88)*(MD.hunde?rap?.8:MD.hunde:1))")
# 7 andolan
r("const am=Math.min(46,Math.max(24,.4*Math.abs((K.length?K[0]:c+100)-c)))","const am=MD.andolan||Math.min(46,Math.max(24,.4*Math.abs((K.length?K[0]:c+100)-c)))")
r("c+y*(.5-.5*Math.cos(2*Math.PI*j/6))-3)","c+y*(.5-.5*Math.cos(2*Math.PI*j/6))-(MD.andolan?.58*y*Math.min(1,k+j/3):3))")
# 8 caída final
r("if(fin)pon(Math.max(P[P.length-1][0]+.01,d+x0)","""const suelta=fin&&!sitar&&!rap&&!n.an&&MD.cae&&n.r!=='sam'&&n.r!=='tihai'&&d>.5&&rnd()<MD.cae?(ve.sube[g]||[]).filter(k=>ve.va(n.s,n.s+k)):[];
  if(suelta.length){while(P.length>2&&P[P.length-1][0]>x0+d-.37&&Math.abs(P[P.length-1][1]-c)<40)P.pop();const k=suelta.reduce((a,b)=>b>a?b:a);pon(x0+d-.36,c);llega(P[P.length-1][0]+.002,.26,centsR(R,n.s+k),'')} // al soltar la frase la voz resbala hacia la vecina grave que el raga sí recorre
  else if(fin)pon(Math.max(P[P.length-1][0]+.01,d+x0)""")
r("{quieto:id==='alap'&&F[0].t<240,libre:suelto,pre}","{quieto:id==='alap'&&F[0].t<240,libre:suelto,ligero:id==='madhya'||id==='drut',pre}")
r("llega(Math.max(x0-d*.22,P[P.length-1][0]+.002),d*.48,c,'')","llega(Math.max(x0-d*.22,P[P.length-1][0]+.002),MD.sube&&!sitar&&c>cur()?Math.min(d*.48,.09+.00012*(c-cur())):d*.48,c,'')")
r("function pronuncia(F,R,ins,rnd,o={}){","function pronuncia(F,R,ins,rnd,o={}){if(MD.recto&&(F[0].rap||o.ligero)&&ins!=='sitar'&&ins!=='veena'&&rnd()<MD.recto)F=F.map(n=>({...n,gk:0})); // sapat: parte de las carreras se canta recta\n ")
r("!n.an&&d>.85&&rnd()<.75)","!n.an&&d>.85&&rnd()<(sitar?.75:MD.silaba))")
r("(o.quieto?.7:o.libre?.9:GK.toque)","(o.quieto?.7:o.libre?.9:sitar?GK.toque:MD.toque)")
r("llega(P[P.length-1][0]+.002,l*rnd.r(1.2,2.8),c,'para')","llega(P[P.length-1][0]+.002,l*(MD.sube&&!sitar&&y<c?rnd.r(.7,1.5):rnd.r(1.2,2.8)),c,'para')")
r("(k0>-3?.8:.45)*(o.libre?1:.5)","(k0>-3?.8:.45)*(o.libre?1:MD.hondo)")
r("(o.libre?GK.corteP:.92)","(o.libre?GK.corteP:sitar?.92:MD.corta)")
r("rnd.r(.3,.6)*(.8+h/900));P.push([-pre,c-h0]);if(rnd()<.75)pon(-pre+rnd.r(.05,.14)","rnd.r(.3,.6)*(.8+h/900)*(MD.entra||1));P.push([-pre,c-h0]);if(rnd()<.75)pon(-pre+rnd.r(.05,MD.entra?.24:.14)")
r("c-h0-rnd.r(0,25));if(km)","c-h0+(MD.entra?rnd.r(.1,.3)*Math.min(h0,300):-rnd.r(0,25)));if(km)")
r("pon(P[P.length-1][0]+.06,y)}","pon(P[P.length-1][0]+(MD.entra?.05:.06),y)}")
r("(rap?20:rnd.r(15,45))","(rap?20:sitar?rnd.r(15,45):rnd.r(10,28))") # 45 cents bajo Ga ya es la zona de ga
r(" {const u=P[P.length-1][0],x1=F[N-1].t-T0-.05;",''' // por dentro la nota se comba despacio: medido, 8–14 cents de desviación entre 0,3 y 1,5 s frente a 6–8 en Nāda con su temblor de mano
 if(MD.comba&&!sitar&&!corrida){const M=MD.comba*(ins==='voz'?.5:ins==='sarangi'?.8:1),B=[];for(const n of F){if(n.an||n.pul||n.d<.22)continue;const b=n.t-T0+n.d-.04;let a=n.t-T0+.04;while(b-a>.16){const l=b-a<1.3?b-a:rnd.r(.5,1.1);B.push([a,a+l,lim(M*gz()*(n.d<.8?1.4:n.d<1.5?1:.6),-28,28)]);a+=l}}
  if(B.length){const Q=[];let j=0;const y=t=>{while(j<B.length&&B[j][1]<=t)j++;const q=B[j];return q&&t>q[0]?q[2]*Math.sin(Math.PI*(t-q[0])/(q[1]-q[0])):0};for(let i=0;i<P.length;i++){const p=P[i],w=P[i+1];Q.push([p[0],p[1]+y(p[0])]);if(w&&w[0]-p[0]>.07){const n=Math.ceil((w[0]-p[0])/.05);for(let k=1;k<n;k++){const t=p[0]+(w[0]-p[0])*k/n;Q.push([t,p[1]+(w[1]-p[1])*k/n+y(t)])}}}P.length=0;P.push(...Q)}}
 {const u=P[P.length-1][0],x1=F[N-1].t-T0-.05;''')
open('interprete.js','w',encoding='utf8').write(s)
