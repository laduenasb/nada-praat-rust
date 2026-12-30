(() => {
  const box = document.createElement('section');
  box.innerHTML = `<h2>Amplitud ciclo a ciclo: shimmer</h2>
<p><small>Mide cuánto varía la amplitud de un ciclo al siguiente. La sección de altura y voz las extrae del audio cargado y puede traerlas aquí. También puedes aportar un AmplitudeTier guardado en Praat con Save as text file, o escribir un par por línea, tiempo en segundos y amplitud, con punto decimal.</small></p>
<label>Archivo AmplitudeTier de Praat o lista de pares<input id="shFile" type="file" accept=".AmplitudeTier,.txt,.csv,.tsv"></label>
<label>Pares tiempo, amplitud o texto del AmplitudeTier<textarea id="shText" rows="6" spellcheck="false" placeholder="0.100, 0.21&#10;0.110, 0.22&#10;0.120, 0.20" style="display:block;width:100%;margin:4px 0 12px;padding:10px;background:#321c2b;color:#f7ecef;border:1px solid #7a5269;border-radius:8px;font:14px/1.5 Consolas,monospace;resize:vertical"></textarea></label>
<form id="shForm" novalidate>
<label>Periodo mínimo (s)<input id="shPmin" type="number" step="any" value="0.0001"></label>
<label>Periodo máximo (s)<input id="shPmax" type="number" step="any" value="0.02"></label>
<label>Factor máximo de amplitud<input id="shFactor" type="number" step="any" value="1.6"></label>
<button id="shRun">Medir shimmer</button></form>
<p id="shMsg" role="status"></p>
<div style="overflow-x:auto"><table id="shOut" hidden style="width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums;text-align:left"><thead><tr><th>Medida<th>Valor<th>Valor devuelto por la rutina<th>Grupos usados<th>Qué compara</thead><tbody></tbody></table></div>
<small>Un grupo de puntos consecutivos cuenta si todos sus intervalos están entre los dos límites de periodo y ninguna amplitud supera a su vecina en más del factor máximo. Si los dos límites de periodo son iguales, se aceptan todos los intervalos, pero el factor de amplitud sigue activo. Con el valor 0.02 s quedan fuera los periodos de alturas inferiores a 50 Hz; súbelo para voces o tonos más graves.<br>
Los porcentajes son relativos a la amplitud media de todos los puntos salvo el último, pasen o no los filtros, como en Praat. «Indefinido» no significa cero: faltan grupos válidos, la media es cero o, en dB, hay amplitudes de signo contrario. Hacen falta al menos 2 puntos para el shimmer local, 3 para APQ3 y DDA, 5 para APQ5 y 11 para APQ11. Si un tiempo se repite, se conserva el primer punto.<br>
La escala de amplitud no altera el resultado, pero debe ser lineal, no en dB. Un crescendo, un trémolo o el ruido de fondo también aumentan el shimmer.<br>
Procedencia: traducción a Rust de fon/AmplitudeTier.cpp de Praat 7.0.04, de Paul Boersma. GPL-3.0-or-later.</small>`;
  [...document.querySelectorAll('section')].pop().after(box);

  let token = 0;
  const msg = (s, bad) => { $('shMsg').textContent = s; $('shMsg').style.color = bad ? '#ffb4a8' : '#f2b04a'; };
  const reset = () => { token++; $('shOut').hidden = true; $('shRun').disabled = false; msg('Aporta las amplitudes y pulsa Medir shimmer.'); };
  const show = (v, scale, unit) => v == null ? 'indefinido' : `${v === 0 ? 0 : +(v * scale).toPrecision(6)} ${unit}`;

  $('shFile').onchange = async () => {
    const f = $('shFile').files[0];
    reset();
    if (!f) return;
    const id = token;
    if (f.size > 8 * 1024 * 1024) return msg('El archivo supera 8 MiB.', true);
    try {
      const text = await f.text();
      if (id !== token) return;
      $('shText').value = text;
      msg(`${f.name} listo. Pulsa Medir shimmer.`);
    } catch { if (id === token) msg('No se pudo leer el archivo.', true); }
  };
  box.addEventListener('input', e => { if (e.target !== $('shFile')) reset(); });

  $('shForm').onsubmit = async e => {
    e.preventDefault();
    reset();
    // El motor no decodifica %2B: 1e+3 y 1e3 son el mismo número.
    const id = token, field = k => $('sh' + k).value.replace('+', '');
    const q = new URLSearchParams({pmin: field('Pmin'), pmax: field('Pmax'), factor: field('Factor')});
    if (!$('shText').value.trim()) return msg('Escribe los pares tiempo, amplitud o elige un archivo.', true);
    $('shRun').disabled = true;
    msg('Calculando…');
    try {
      const r = await fetch('/shimmer?' + q, {method: 'POST', body: $('shText').value})
        .catch(() => { throw Error('Sin conexión con el motor.'); });
      if (!r.ok) throw Error(await r.text() || `Error ${r.status} del motor.`);
      const d = await r.json();
      if (id !== token) return;
      const row = (name, m, scale, unit, what) => [name, show(m.value, scale, unit), m.value, m.groups, what];
      const rows = [
        row('Shimmer (local)', d.local, 100, '%', 'Cada amplitud con la siguiente'),
        row('Shimmer (local, dB)', d.local_db, 1, 'dB', 'Lo mismo, como cociente en decibelios'),
        row('Shimmer (APQ3)', d.apq3, 100, '%', 'Cada amplitud con la media de 3'),
        row('Shimmer (APQ5)', d.apq5, 100, '%', 'Cada amplitud con la media de 5'),
        row('Shimmer (APQ11)', d.apq11, 100, '%', 'Cada amplitud con la media de 11'),
        row('Shimmer (DDA)', d.dda, 100, '%', 'Diferencias entre diferencias; es 3 × APQ3'),
      ];
      $('shOut').tBodies[0].replaceChildren(...rows.map(cells => {
        const tr = document.createElement('tr');
        cells.forEach(v => {
          const td = tr.insertCell();
          td.textContent = v ?? 'indefinido';
          td.style.cssText = 'padding:6px 12px 6px 0;border-top:1px solid #5b3a4f';
        });
        return tr;
      }));
      $('shOut').hidden = false;
      const parts = [d.praat_file ? 'AmplitudeTier de Praat' : 'Lista de pares', `puntos: ${d.points}`];
      if (d.repeated) parts.push(`descartados por tiempo repetido: ${d.repeated}`);
      if (d.mean_amplitude != null) parts.push(`amplitud media: ${+d.mean_amplitude.toPrecision(6)}`);
      parts.push(`dominio ${d.xmin}–${d.xmax} s`);
      msg(parts.join(' · '));
    } catch (err) { if (id === token) msg(err.message, true); }
    finally { if (id === token) $('shRun').disabled = false; }
  };
  reset();
})();
