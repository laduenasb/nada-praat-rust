(() => {
  const box = document.createElement('section');
  box.innerHTML = `<h2>De pulsos a altura: PitchTier</h2>
<p><small>Convierte cada intervalo entre dos pulsos consecutivos en un punto de altura: el tiempo es el centro del intervalo y la frecuencia, el inverso de su duración. Puedes traer los pulsos de la sección de jitter, elegir un archivo PointProcess o pegar los tiempos en segundos, con punto decimal, separados por espacios o líneas.</small></p>
<div class="bar">
<button id="plJitter" type="button">Usar los pulsos de jitter</button>
<label>Archivo PointProcess de Praat<input id="plFile" type="file" accept=".PointProcess,.txt"></label>
</div>
<label>Tiempos de los pulsos (s) o texto del PointProcess<textarea id="plText" rows="6" spellcheck="false" placeholder="0.100 0.110 0.121 0.131 …" style="display:block;width:100%;margin:4px 0 12px;padding:10px;background:#321c2b;color:#f7ecef;border:1px solid #7a5269;border-radius:8px;font:14px/1.5 Consolas,monospace;resize:vertical"></textarea></label>
<form id="plForm" novalidate>
<label>Dominio: inicio (s)<input id="plXmin" type="number" step="any" value="0"></label>
<label>Dominio: final (s)<input id="plXmax" type="number" step="any" placeholder="último pulso"></label>
<label>Intervalo máximo (s)<input id="plMax" type="number" step="any" value="0.02"></label>
<button id="plRun">Convertir en PitchTier</button></form>
<p id="plMsg" role="status"></p>
<div id="plOut" hidden>
<div class="bar">
<button id="plSend" type="button">Pasar a PitchTier</button>
<button id="plCopy" type="button">Copiar puntos</button>
<button id="plCsv" type="button">Descargar CSV</button>
<button id="plSave" type="button">Descargar PitchTier de Praat</button>
</div>
<div tabindex="0" role="region" aria-label="Puntos de altura" style="max-height:320px;overflow:auto;margin:12px 0;border:1px solid #5b3a4f;border-radius:8px;padding:0 12px"><table style="width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums;text-align:left"><thead><tr><th>Punto<th>Tiempo (s)<th>Altura (Hz)</thead><tbody id="plRows"></tbody></table></div>
</div>
<small>Los intervalos mayores que el máximo no producen punto, de modo que las pausas quedan vacías. Con 0.02 s se descartan las alturas inferiores a 50 Hz; súbelo para voces o tonos más graves. Esta rutina no aplica el periodo mínimo ni el factor máximo del jitter. Dos pulsos en el mismo instante dan una altura infinita: aparece como «indefinida» y no se envía, ni se copia, ni se guarda en el PitchTier. Un archivo de Praat trae su propio dominio y sustituye al escrito aquí.<br>
Procedencia: traducción a Rust de PointProcess_to_PitchTier, fon/PitchTier_to_PointProcess.cpp de Praat 7.0.04, de Paul Boersma. GPL-3.0-or-later.</small>`;
  [...document.querySelectorAll('section')].pop().after(box);

  const el = id => document.getElementById(id), SHOWN = 500;
  let token = 0, result = null;
  const msg = (s, bad) => { el('plMsg').textContent = s; el('plMsg').style.color = bad ? '#ffb4a8' : '#f2b04a'; };
  const reset = () => {
    token++; result = null;
    el('plOut').hidden = true; el('plRun').disabled = false;
    msg('Aporta los pulsos y pulsa Convertir en PitchTier.');
  };
  const finite = () => result.points.filter(p => p[1] != null);
  const download = (name, text) => {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([text], {type: 'text/plain;charset=utf-8'}));
    a.download = name; a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  };

  el('plJitter').disabled = !el('jtText');
  el('plJitter').onclick = () => {
    reset();
    if (!el('jtText').value.trim()) return msg('La sección de jitter no tiene pulsos todavía.', true);
    if (el('jtXmin').validity.badInput || el('jtXmax').validity.badInput) return msg('Revisa el dominio en la sección de jitter.', true);
    el('plText').value = el('jtText').value;
    el('plXmin').value = el('jtXmin').value;
    el('plXmax').value = el('jtXmax').value;
    el('plFile').value = '';
    msg('Pulsos y dominio copiados de jitter. Pulsa Convertir en PitchTier.');
  };
  el('plFile').onchange = async () => {
    const f = el('plFile').files[0];
    reset();
    if (!f) return;
    const id = token;
    if (f.size > 8 * 1024 * 1024) return msg('El archivo supera 8 MiB.', true);
    try {
      const text = await f.text();
      if (id !== token) return;
      el('plText').value = text;
      msg(`${f.name} listo. Pulsa Convertir en PitchTier.`);
    } catch { if (id === token) msg('No se pudo leer el archivo.', true); }
  };
  box.addEventListener('input', e => { if (e.target !== el('plFile')) reset(); });

  el('plForm').onsubmit = async e => {
    e.preventDefault();
    reset();
    if (el('plXmax').validity.badInput) return msg('El final del dominio no es un número.', true);
    const id = token;
    const q = new URLSearchParams({maximo: el('plMax').value, xmin: el('plXmin').value, xmax: el('plXmax').value});
    el('plRun').disabled = true;
    msg('Convirtiendo…');
    try {
      const r = await fetch('/pulsos?' + q, {method: 'POST', body: el('plText').value})
        .catch(() => { throw Error('Sin conexión con el motor.'); });
      if (!r.ok) throw Error(await r.text() || `Error ${r.status} del motor.`);
      const d = await r.json();
      if (id !== token) return;
      result = d;
      const n = d.points.length, usable = finite(), outside = usable.filter(p => p[0] < d.xmin || p[0] > d.xmax).length;
      el('plRows').replaceChildren(...d.points.slice(0, SHOWN).map(([t, hz], i) => {
        const tr = document.createElement('tr');
        for (const v of [i + 1, t.toFixed(6), hz == null ? 'indefinida' : hz.toFixed(3)]) {
          const td = tr.insertCell();
          td.textContent = v;
          td.style.cssText = 'padding:6px 12px 6px 0;border-top:1px solid #5b3a4f';
        }
        return tr;
      }));
      el('plOut').hidden = !n;
      el('plSend').disabled = el('plCopy').disabled = el('plSave').disabled = !usable.length;
      const notes = [`${d.praat_file ? 'PointProcess de Praat' : 'lista escrita'} · ${d.pulses} pulsos`,
        `${d.accepted} de ${d.intervals} intervalos aceptados`, `${n} puntos`, `dominio ${d.xmin}–${d.xmax} s`];
      if (n > usable.length) notes.push(`${n - usable.length} con altura indefinida`);
      if (outside) notes.push(`${outside} fuera del dominio`);
      if (n > SHOWN) notes.push(`la tabla muestra los primeros ${SHOWN}; la exportación los incluye todos`);
      if (!n) notes.push(d.intervals ? 'ningún intervalo cabe en el máximo indicado' : 'hacen falta al menos dos pulsos');
      msg(notes.join(' · '), !n);
    } catch (err) { if (id === token) msg(err.message, true); }
    finally { if (id === token) el('plRun').disabled = false; }
  };

  el('plSend').onclick = () => {
    const points = finite();
    window.dispatchEvent(new CustomEvent('nada-pitchtier', {detail: {points, xmin: result.xmin, xmax: result.xmax}}));
    msg(`${points.length} puntos enviados. Continúa en la sección PitchTier.`);
  };
  el('plCopy').onclick = async () => {
    // Sin encabezado ni alturas indefinidas, para poder pegar el texto en la sección PitchTier.
    const text = finite().map(([t, hz]) => `${t}\t${hz}\n`).join('');
    const id = token;
    let ok = true;
    try { await navigator.clipboard.writeText(text); } catch {
      // Sin permiso de portapapeles se recurre a la selección de un campo temporal.
      const area = document.createElement('textarea');
      area.value = text; area.style.cssText = 'position:fixed;opacity:0';
      box.append(area); area.select();
      ok = document.execCommand('copy');
      area.remove();
    }
    if (id !== token) return;
    msg(ok ? 'Puntos copiados: tiempo y Hz separados por tabulador.' : 'No se pudo copiar. Usa Descargar CSV.', !ok);
  };
  el('plCsv').onclick = () => download('pulsos-altura.csv',
    'tiempo_s,altura_Hz\n' + result.points.map(([t, hz]) => `${t},${hz ?? ''}\n`).join(''));
  el('plSave').onclick = () => download('pulsos.PitchTier', result.pitchtier);
  reset();
})();
