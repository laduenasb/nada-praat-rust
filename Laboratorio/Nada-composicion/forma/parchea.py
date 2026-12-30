# Genera compositor.js (copia modificada) a partir del original. Cada cambio cuelga de un interruptor de PF para poder medirlo por separado.
import io,os
A=os.path.dirname(os.path.abspath(__file__));s=io.open(A+'/../../../Nada - codigo/src/compositor.js',encoding='utf8',newline='').read()
def c(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a[:90]);s=s.replace(a,b)
c("const MARGEN=1.1;","""/* Forma medida en 88 extractos de canto (Laboratorio/Nada-composicion/forma). Cada interruptor es un cambio que se puede quitar:
   tempo: la matra se acorta despacio y nunca retrocede · aire: silencios cortos y frecuentes, notas sostenidas también con tala ligero ·
   ciclo: en el tempo lento se calla tras el sam y la densidad crece hacia el siguiente · dhrupad: sin taan, más lento y sostenido · registro: el esbozo inicial ya abre el registro; el drut expone abajo antes de subir ·
   finales: no toda frase acaba en la nota del capítulo; muchas bajan a otro reposo del raga */
const PF={tempo:1,aire:1,ciclo:1,dhrupad:1,registro:1,finales:1};
const LENTA={bada:.009,madhya:.012,drut:.015,chautal:.02}; // cuánto se acorta la matra por minuto: mediana medida 1,0, 0,6, 0,7 y 2,3 %; dentro del reparto entre cantantes
const MARGEN=1.1;""")
# --- tempo
c("T=ritmo();\n  S.partes","T=ritmo();const sigue=()=>PF.tempo?Math.min(T,ritmo()):ritmo(); // frenar se tiene por defecto (AUTRIM) y solo 3 de 79 grabaciones lo hacen: un gesto de calma detiene la aceleración, no la invierte\n  S.partes") if "T=ritmo();\n  S.partes" in s else c("T=ritmo();\r\n  S.partes","T=ritmo();const sigue=()=>PF.tempo?Math.min(T,ritmo()):ritmo();\r\n  S.partes")
c("/(lento?230:42)*Math.PI));T=ritmo();","/(lento?230:42)*Math.PI));T=sigue();")
c("tala('ektaal',fin,4,2.8,","tala('ektaal',fin,...(PF.tempo?laya(id,3.6,fin):[4,2.8]),")
c("fin,.82,.58,'medio'","fin,...(PF.tempo&&ses.forma==='khayal'?laya(id,.76,fin):[.82,.58]),'medio'")
c("tala('tintal',fin,.42,.28,","tala('tintal',fin,...(PF.tempo&&ses.forma==='khayal'?laya(id,.4,fin):[.42,.28]),")
c("tala('chautal',fin,1.18,1.06,","tala('chautal',fin,...(PF.dhrupad?laya(id,1.4,fin):[1.18,1.06]),")
c(" const suma=F.plan"," const laya=(id,T0,fin)=>[T0,T0*Math.pow(1-LENTA[id],(fin-t)/60)];\n const suma=F.plan")
# --- aire
c("if(lib<(lento?7:6*T)||rnd()>mez(.45,.85,x))return;const d=lento?Math.min(lib*.65,rnd.r(3.5,8.5)):T*Math.min(Math.floor(lib/T*.6),3+Math.floor(rnd()*mez(5,9,x))),h=t+d",
  "const av2=PF.aire&&(ses.forma==='khayal'||dhr&&PF.dhrupad),raro=rnd()<.1;if(lib<(lento?7:6*T)||rnd()>(av2?(dhr?.07:lento?.2:(modo==='rapido'?.36:.3)*(modo==='rapido'?1:mez(1.7,.4,lim((t-sam)/(K.n*T),0,1)))):mez(.45,.85,x)))return;const d=av2&&!raro?(lento?rnd.r(1,2.3):T*Math.max(1,Math.min(Math.floor(lib/T*.5),Math.round(rnd.r(.5,2.3)/T)))):lento?Math.min(lib*.65,rnd.r(3.5,PF.aire?6:8.5)):T*Math.min(Math.floor(lib/T*.6),3+Math.floor(rnd()*mez(5,9,x))),h=t+d")
c("D=f.n.map((q,i)=>i===f.n.length-1?T*rnd.de([1,1.5,2]):q.an?T:","D=f.n.map((q,i)=>i===f.n.length-1?(posa?T*Math.max(1,Math.round(rnd.r(...(dhr?[2,5.5]:[1.6,4.2]))/T*2)/2):T*rnd.de([1,1.5,2])):q.an?T:")
c("else{f=rnd()<.22||t-uf>95?","else{const posa=(dhr?PF.dhrupad:PF.aire&&ses.forma==='khayal')&&rnd()<(dhr?.6:mez(.5,.34,x)*mez(1.5,.4,fc));f=rnd()<.22||t-uf>95?")
c("pausa(lento?mez(2.4,.9,e)*rnd.r(.6,1.3):T*rnd.de([.5,1]));descanso(tope,x)}","pausa(lento?(PF.aire?mez(.75,.5,e):mez(2.4,.9,e))*rnd.r(.6,1.3):PF.aire?T/2*Math.max(1,Math.round(rnd.r(.45,1)/T*2)):T*rnd.de([.5,1]));descanso(tope,x)}")
# --- ciclo
c("const caer=(f,sam,ancho)=>{","const MK=lento&&PF.ciclo&&ses.forma==='khayal'?4.3/T:PF.ciclo&&modo==='medio'&&ses.forma==='khayal'?Math.round(3/T*2)/2:K.mk; /* la mukhda lenta dura unos segundos, no unas matras: 4,5 s medidos */const caer=(f,sam,ancho)=>{")
c("const hold=Math.min(lento?4.2:2.4,T*(lento?1.4:2));","const hold=lento&&PF.ciclo?rnd.r(1.2,2.8):Math.min(lento?4.2:2.4,T*(lento?1.4:2));")
c("let sam=t+K.mk*T+.4;caer(mk,sam,K.mk*T);","let sam=t+MK*T+.4;caer(mk,sam,MK*T);")
c("let tope=cae?sig-K.mk*T:sig","let tope=cae?sig-MK*T:sig")
c("else if(cae)caer(vuelta(),sig,K.mk*T);","else if(cae)caer(vuelta(),sig,MK*T);")
c("   while(t<tope-1){escuchar();\n","   if(lento&&PF.ciclo&&!callar)t=Math.min(tope,t+rnd.r(.8,3)); // dicho el sam, quien canta calla un momento: el primer octavo del ciclo es el más vacío\n   while(t<tope-1){escuchar();const fc=lim((t-sam)/L,0,1);\n") if "   while(t<tope-1){escuchar();\n" in s else c("   while(t<tope-1){escuchar();\r\n","   if(lento&&PF.ciclo&&!callar)t=Math.min(tope,t+rnd.r(.8,3));\r\n   while(t<tope-1){escuchar();const fc=lim((t-sam)/L,0,1);\r\n")
c("D=libre(f.n,lim(e+.04,0,1),1,f.foco)}","D=libre(f.n,lim(e+.04+(PF.ciclo?.6*(fc-.45):0),0,1),1,f.foco);if(PF.ciclo)D=D.map((y,i)=>y*(i===D.length-1?mez(.8,.6,fc):mez(1.7,.6,fc)))}")
c("mez(.45,1.15,ole):0)","mez(.45,1.15,ole)*(PF.ciclo?mez(.2,1.6,fc):1):0)")
c("mez(.62,1.05,modo==='rapido'?.4+.6*x:x*.7)*mez(.66,1.1,ole)","(PF.aire&&ses.forma==='khayal'?(modo==='rapido'?.38:.45):1)*mez(.62,1.05,modo==='rapido'?.4+.6*x:x*.7)*mez(.66,1.1,ole)")
c("{min:av>9?2:1,max:av>18?3:2,lo:suelo(meta)","{min:PF.ciclo?(fc>.5?2:1):av>9?2:1,max:PF.ciclo?(fc>.6?3:2):av>18?3:2,lo:suelo(meta)")
c("if(av<(lento?4:cae?4*T:2*T))break;","if(av<(lento?4:av2T?2*T:cae?4*T:2*T))break;")
c("let s=D.reduce((a,b)=>a+b,0);if(s>av-.05){if(lento","let s=D.reduce((a,b)=>a+b,0);if(av2T&&s>av-.05&&D[D.length-1]-(s-av+.06)>=T){D[D.length-1]-=s-av+.06;s=av-.06}if(s>av-.05){if(lento") # antes de callar cuatro tiempos, se acorta la última nota
c("const dhr=modo==='dhrupad';","const dhr=modo==='dhrupad',av2T=!lento&&(dhr?PF.dhrupad:PF.aire&&ses.forma==='khayal');")
c("!lento&&!q.an&&rnd()<mez(.5,.8,x)*mw)","!lento&&!q.an&&!(av2T&&D[i]>1.2)&&rnd()<mez(.5,.8,x)*mw)") # la nota que se sostiene, se sostiene: sin gamak
c("!lento&&rnd()<.6&&R.nombre!=='Marwa'?.95:0","!lento&&rnd()<(av2T?.25:.6)&&R.nombre!=='Marwa'?.95:0")
# --- dhrupad
c("if(rnd()<pt*(1+bias*.8)&&taan<","if(!(dhr&&PF.dhrupad)&&rnd()<pt*(1+bias*.8)&&taan<")
c("const g=rnd.de(dhr?LAYA[Math.min(3,Math.floor(x*4))]:","const g=rnd.de(dhr?(PF.dhrupad&&rnd()<.75?[[1],[1.5,.5,1],[1,1,.5,.5]]:LAYA[Math.min(3,Math.floor(x*4))]):")
c("if(e>.27&&S.notas.length&&t-arranque>38","if(!(PF.dhrupad&&ses.forma==='dhrupad')&&e>.27&&S.notas.length&&t-arranque>38")
c("if(modo!=='pulso'&&x>.12&&(j%3===1||jh)","if(modo!=='pulso'&&!(PF.dhrupad&&ses.forma==='dhrupad')&&x>.12&&(j%3===1||jh)")
c("if(dhr&&c>1&&rnd()<mez(.18,.42,x))","if(dhr&&c>1&&rnd()<(PF.dhrupad?mez(.1,.3,x):mez(.18,.42,x)))")
# --- registro
c("const pesos=metas.reduce((a,m)=>a+peso(m),0),dm=()=>(fin-t0)*peso(meta)/pesos;","const pz=m=>PF.registro&&!lento&&!dhr?Math.min(1.3,peso(m)):peso(m),pesos=metas.reduce((a,m)=>a+pz(m),0),dm=()=>(fin-t0)*pz(meta)/pesos;")
# mientras el drut y la laya media exponen su primera idea, no se pisa el Sa agudo: eso es de la antara
i=s.index(' function tala(');j=s.index(' /* dos manos, no tres');s=s[:i]+s[i:j].replace('techo(meta)','tch(meta)').replace("const K=TALAS[id],","const tch=m=>PF.registro&&ses.forma==='khayal'&&modo!=='lento'&&mi===0&&!bias?Math.min(techo(m),11):techo(m);const K=TALAS[id],",1)+s[j:]
c("if(ses.forma==='khayal')alap(fin,camino(M).slice(0,4),.2,.34);","if(ses.forma==='khayal')alap(fin,PF.registro?esbozo(M):camino(M).slice(0,4),.2,.34);")
c("'lento',camino(M),{e0:.27","'lento',PF.registro?M.filter((m,i)=>m>=0||!i&&m<0):camino(M),{e0:.27")
c("ses.forma==='khayal'?moradas(M,true):alto","ses.forma==='khayal'?(PF.registro?moradas(M):moradas(M,true)):alto")
c(" const cama=(v,d)=>"," /* esbozo: el alap breve del khayal ya recorre el raga: Sa, el grave, sube hasta la nota de reposo más alta bajo el Sa agudo y vuelve (51 extractos) */\n const esbozo=M=>{const a=M.filter(m=>m>3&&m<12&&R.nyasG.includes(grado(m))),z=a.length?Math.max(...a):5,b=a.filter(m=>m<z)[0];return[M[0],...graves.slice(0,1),...(b!=null?[b]:[]),z,M[0]].filter((x,k,v)=>!k||x!==v[k-1])};\n const cama=(v,d)=>")
c("if(!(dhr&&PF.dhrupad)&&rnd()<pt*(1+bias*.8)","if(!(dhr&&PF.dhrupad)&&rnd()<pt*(av2T?mez(.4,1.6,fc):1)*(1+bias*.8)")
c("const tch=m=>","ligera=modo!=='lento'&&ses.forma==='khayal';const tch=m=>")
c("const ZONA=.8,","let ligera=false;const ZONA=.8,")
c("if(rnd()>=ZONA)return[lo,hi]","if(rnd()>=(PF.registro&&ligera?.94:ZONA))return[lo,hi]") # cada minuto de canto ocupa unas nueve notas de ancho, no doce
# --- finales
c("if(!z&&foco!=null)d*=x.s===foco?1.6:.85;","if(!z&&foco!=null)d*=x.s===foco?(PF.finales&&(ses.forma==='khayal'||ses.forma==='dhrupad')?1.2:1.6):.85;")
c("D=D.map((y,i)=>y*(i===D.length-1?","D=D.map((y,i)=>y*(i===D.length-1?(corta?.55:1)*")
c("if(lento){f=rnd()<.18||t-uf>95?","if(lento){const corta=PF.aire&&rnd()<.33;f=rnd()<.18||t-uf>95?") # entre frases largas, algunas de un solo giro
c("max:PF.ciclo?(fc>.6?3:2):av>18?3:2,","max:corta?1:PF.ciclo?(fc>.6?3:2):av>18?3:2,")
c("{min:PF.ciclo?(fc>.5?2:1)","{min:corta?1:PF.ciclo?(fc>.5?2:1)")
c("const[lo,hi]=zona(meta,o.lo,o.hi);return{...cadena(meta,{...o,lo,hi}),foco:meta}","const[lo,hi]=zona(meta,o.lo,o.hi);let z=meta;if(PF.finales&&(ses.forma==='khayal'||ses.forma==='dhrupad')&&rnd()<OTRO){const B=[];for(let s=meta-1;s>=Math.max(lo,meta-9);s--)if(R.nyasG.includes(grado(s))&&(R.finG[grado(s)]||'baja')==='baja'&&R.cel.some(c=>c.z===s&&c.lo>=lo&&c.hi<=hi))B.push(s);if(B.length)z=B[Math.floor(rnd()**1.6*B.length)]}return{...cadena(z,{...o,lo,hi}),foco:z===meta||rnd()<.5?meta:null}")
c("const ZONA=","const OTRO=.5,ZONA=") if s.count("const ZONA=")==1 else None
c("const g=rnd.de(dhr?","const g=rnd.de(av2T&&!dhr&&rnd()<(T<.55?.6:.9)-1.9*fc?(T<.55?[[2],[2,1,1],[1]]:[[1],[1,.5,.5],[1.5,.5]]):dhr?") # recién dicho el sam se camina; hacia el siguiente se corre
io.open(A+'/compositor.js','w',encoding='utf8',newline='').write(s);print('ok')
