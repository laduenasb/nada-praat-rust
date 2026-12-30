/* Juez D · detector de copia: alineamiento local (Smith-Waterman) de intervalos y proporciones de duracion.
   Es ciego a la transposicion y al tempo global. Un intervalo raro pesa mas que uno comun (bits). */
const TAM=61,C=30;
function pesos(seqs){const h=new Float64Array(TAM).fill(1);let n=TAM;for(const s of seqs)for(let i=1;i<s.length;i++){h[Math.max(0,Math.min(TAM-1,s[i][2]-s[i-1][2]+C))]++;n++}return Float32Array.from(h,x=>Math.min(6,-Math.log2(x/n)))}
function ficha(s){const n=Math.max(0,s.length-1),iv=new Uint8Array(n),r=new Float32Array(n);for(let i=0;i<n;i++){iv[i]=Math.max(0,Math.min(TAM-1,s[i+1][2]-s[i][2]+C));const a=Math.min(3,i?s[i][0]-s[i-1][0]:s[i][1]),b=Math.min(3,s[i+1][0]-s[i][0]);r[i]=Math.log2(Math.max(.05,b)/Math.max(.05,a))}return{iv,r,n}}
const FALLO=-4,HUECO=-4,LEJOS=-1.5;
function alinea(A,B,W){const m=B.n;let H=new Float32Array(m+1),L=new Uint16Array(m+1),mx=0,ml=0,ei=0,ej=0;
 for(let i=0;i<A.n;i++){let d=0,dl=0,iz=0,il=0;const x=A.iv[i],w=W[x],ra=A.r[i];for(let j=1;j<=m;j++){const ar=H[j],al=L[j];let s,l;if(B.iv[j-1]===x){const q=Math.abs(ra-B.r[j-1]);s=d+w+(q<.5?1:q<1?0:LEJOS);l=dl+1}else{s=d+FALLO;l=dl+1}
   if(ar+HUECO>s){s=ar+HUECO;l=al}if(iz+HUECO>s){s=iz+HUECO;l=il}if(s<=0){s=0;l=0}d=ar;dl=al;H[j]=s;L[j]=l;iz=s;il=l;if(s>mx){mx=s;ml=l;ei=i;ej=j-1}}}
 return{bits:+mx.toFixed(1),notas:ml+1,fin:[ei+1,ej+1]}}
module.exports={pesos,ficha,alinea};
