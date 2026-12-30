// Rehace src/compositor.js y src/auditor.js a partir de los de Nada - codigo con dos cambios mínimos. Sirve también tras otros parches: falla si no encuentra el sitio.
const fs=require('fs'),p=require('path'),R=p.join(__dirname,'../../../../Nada - codigo/src/'),D=p.join(__dirname,'../src/');
const cambia=(f,L)=>{let t=fs.readFileSync((process.argv[2]||R)+f,'utf8');for(const[a,b]of L){if(t.split(a).length!==2)throw Error(f+': no encuentro una vez «'+a+'»');t=t.replace(a,()=>b)}fs.writeFileSync(D+f,t)};
cambia('compositor.js',[['function componer(ses){','function componer(ses,R=RAGAS[ses.raga]){'],[' const R=RAGAS[ses.raga],F=FORMAS[ses.forma]',' const F=FORMAS[ses.forma]']]);
cambia('auditor.js',[["pon('dura','Dura al menos 30 minutos',true,S.dur>=1800,min(S.dur));","{const u=N[N.length-1];pon('dura','Dura lo que se pidió',true,S.dur===S.ses.min*60&&u.t+u.d<=S.dur,min(S.dur))}"]]);
