(() => {
  const box = document.createElement('section');
  box.innerHTML = `<h2>Periodicidad: jitter</h2>
<p><small>Mide cuánto varía la duración de un ciclo al siguiente a partir de los tiempos de los pulsos. Para medir el audio cargado usa la sección de altura y voz, que detecta los pulsos y puede traerlos aquí. También puedes aportar un PointProcess guardado en Praat con Save as text file, o escribir los tiempos en segundos, con punto decimal, separados por espacios o líneas.</small></p>
<label>Archivo PointProcess de Praat<input id="jtFile" type="file" accept=".PointProcess,.txt"></label>
<label>Tiempos de los pulsos (s) o texto del PointProcess<textarea id="jtText" rows="6" spellcheck="false" placeholder="0.100 0.110 0.121 0.131 …" style="display:block;width:100%;margin:4px 0 12px;padding:10px;background:#321c2b;color:#f7ecef;border:1px solid #7a5269;border-radius:8px;font:14px/1.5 Consolas,monospace;resize:vertical"></textarea></label>
<form id="jtForm" novalidate>
<label>Dominio: inicio (s)<input id="jtXmin" type="number" step="any" value="0"></label>
<label>Dominio: final (s)<input id="jtXmax" type="number" step="any" placeholder="último pulso"></label>
<label>Ventana: desde (s)<input id="jtTmin" type="number" step="any" value="0"></label>
<label>Ventana: hasta (s)<input id="jtTmax" type="number" step="any" value="0"></label>
<label>Periodo mínimo (s)<input id="jtPmin" type="number" step="any" value="0.0001"></label>
<label>Periodo máximo (s)<input id="jtPmax" type="number" step="any" value="0.02"></label>
<label>Factor máximo<input id="jtFactor" type="number" step="any" value="1.3"></label>
<button id="jtRun">Medir jitter</button></form>
<p id="jtMsg" role="status"></p>
<table id="jtOut" hidden style="width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums;text-align:left"><thead><tr><th>Medida<th>Valor<th>Valor devuelto por la rutina<th>Qué compara</thead><tbody></tbody></table>
<small>Si «desde» no es menor que «hasta», se usa todo el dominio. Si los dos límites de periodo son iguales, se aceptan todos los intervalos. Con el valor 0.02 s quedan fuera los periodos de alturas inferiores a 50 Hz; súbelo para voces o tonos más graves. El factor máximo limita la razón entre intervalos vecinos. Un archivo de Praat trae su propio dominio y sustituye al escrito aquí.<br>
Los porcentajes son relativos al periodo medio. «Indefinido» indica que no quedan suficientes periodos: hacen falta 2 para jitter local, 3 para RAP y DDP, y 5 para PPQ5. No significa cero. El resultado depende de los pulsos aportados; un vibrato o un glissando también aumentan el jitter.<br>
Procedencia: traducción a Rust de fon/PointProcess.cpp y fon/VoiceAnalysis.cpp de Praat 7.0.04, de Paul Boersma. GPL-3.0-or-later.</small>`;
  [...document.querySelectorAll('section')].pop().after(box);

  let token = 0;
  const msg = (s, bad) => { $('jtMsg').textContent = s; $('jtMsg').style.color = bad ? '#ffb4a8' : '#f2b04a'; };
  const reset = () => { token++; $('jtOut').hidden = true; $('jtRun').disabled = false; msg('Aporta los tiempos y pulsa Medir jitter.'); };
  const show = (v, scale, unit) => v == null ? 'indefinido' : `${v === 0 ? 0 : +(v * scale).toPrecision(6)} ${unit}`;
  const percent = v => show(v, 100, '%');

  $('jtFile').onchange = async () => {
    const f = $('jtFile').files[0];
    reset();
    if (!f) return;
    const id = token;
    if (f.size > 8 * 1024 * 1024) return msg('El archivo supera 8 MiB.', true);
    try {
      const text = await f.text();
      if (id !== token) return;
      $('jtText').value = text;
      msg(`${f.name} listo. Pulsa Medir jitter.`);
    } catch { if (id === token) msg('No se pudo leer el archivo.', true); }
  };
  box.addEventListener('input', e => { if (e.target !== $('jtFile')) reset(); });

  $('jtForm').onsubmit = async e => {
    e.preventDefault();
    reset();
    const id = token, field = k => $('jt' + k).value;
    const q = new URLSearchParams({xmin: field('Xmin'), xmax: field('Xmax'), tmin: field('Tmin'), tmax: field('Tmax'),
      pmin: field('Pmin'), pmax: field('Pmax'), factor: field('Factor')});
    if ($('jtXmax').validity.badInput) return msg('El final del dominio no es un número.', true);
    $('jtRun').disabled = true;
    msg('Calculando…');
    try {
      const r = await fetch('/jitter?' + q, {method: 'POST', body: $('jtText').value})
        .catch(() => { throw Error('Sin conexión con el motor.'); });
      if (!r.ok) throw Error(await r.text() || `Error ${r.status} del motor.`);
      const d = await r.json();
      if (id !== token) return;
      const rows = [
        ['Jitter (local)', percent(d.local), d.local, 'Cada periodo con el siguiente'],
        ['Jitter (local, absoluto)', show(d.local_absolute, 1e6, 'µs'), d.local_absolute, 'Lo mismo, en tiempo; la rutina devuelve segundos'],
        ['Jitter (RAP)', percent(d.rap), d.rap, 'Cada periodo con la media de 3'],
        ['Jitter (PPQ5)', percent(d.ppq5), d.ppq5, 'Cada periodo con la media de 5'],
        ['Jitter (DDP)', percent(d.ddp), d.ddp, 'Diferencias entre diferencias; es 3 × RAP'],
        ['Periodo medio', show(d.mean, 1e3, 'ms'), d.mean, 'Intervalos aceptados; la rutina devuelve segundos'],
        ['Desviación típica', show(d.stdev, 1e3, 'ms'), d.stdev, 'Intervalos aceptados; la rutina devuelve segundos'],
      ];
      $('jtOut').tBodies[0].replaceChildren(...rows.map(cells => {
        const tr = document.createElement('tr');
        cells.forEach(v => {
          const td = tr.insertCell();
          td.textContent = v ?? 'indefinido';
          td.style.cssText = 'padding:6px 12px 6px 0;border-top:1px solid #5b3a4f';
        });
        return tr;
      }));
      $('jtOut').hidden = false;
      const source = d.praat_file ? 'PointProcess de Praat' : 'lista escrita';
      msg(`${source} · ${d.points} pulsos, ${d.window_points} en la ventana · ${d.periods} periodos aceptados · dominio ${d.xmin}–${d.xmax} s`);
    } catch (err) { if (id === token) msg(err.message, true); }
    finally { if (id === token) $('jtRun').disabled = false; }
  };
  reset();
})();
