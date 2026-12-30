(() => {
  const box = document.createElement('section');
  box.innerHTML = `<h2>Altura, pulsos, formantes y calidad del sonido</h2>
<p><small>Mide directamente el audio elegido arriba, sin archivos de Praat. Usa el tramo que hayas seleccionado en la curva; si no hay selección, el tramo visible, con un máximo de 60 s.</small></p>
<form id="vzForm" novalidate>
<label>Método de altura<select id="vzMethod" style="display:block;height:40px;background:#321c2b;color:inherit;font:inherit;border:1px solid #7a5269;border-radius:8px;padding:0 10px">
<option value="acf">Autocorrelación filtrada (entonación)</option><option value="ac">Autocorrelación directa</option>
<option value="ccf">Correlación cruzada filtrada</option><option value="cc">Correlación cruzada directa (voz)</option></select></label>
<label>Altura mínima (Hz)<input id="vzFloor" type="number" step="any" value="75"></label>
<label>Altura máxima (Hz)<input id="vzCeil" type="number" step="any" value="800"></label>
<label>Techo de formantes (Hz)<input id="vzFormant" type="number" step="any" value="5500"></label>
<button id="vzRun">Medir el tramo</button></form>
<p id="vzMsg" role="status"></p>
<div id="vzOut" hidden>
<div class="bar"><label>Ver<select id="vzView" style="display:block;height:40px;background:#321c2b;color:inherit;font:inherit;border:1px solid #7a5269;border-radius:8px;padding:0 10px">
<option value="pitch">Altura (Hz)</option><option value="formants">Formantes (Hz)</option><option value="harmonicity">Armonicidad (dB)</option></select></label>
<button id="vzCsv" type="button">Descargar CSV</button><button id="vzPulses" type="button">Llevar pulsos a jitter</button><button id="vzAmps" type="button">Llevar amplitudes a shimmer</button></div>
<div style="height:320px;margin:12px 0;background:#321c2b;border:1px solid #5b3a4f;border-radius:12px;overflow:hidden"><canvas id="vzCv" style="cursor:default" aria-label="Curva medida"></canvas></div>
<div style="overflow-x:auto"><table id="vzTable" style="width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums;text-align:left"><thead><tr><th>Medida<th>Valor<th>Qué indica</thead><tbody></tbody></table></div>
</div>
<small>Un hueco en la altura significa que Praat considera sordo ese cuadro. Jitter, shimmer, armonicidad y CPPS se definieron para una voz sola y sostenida: con tanpura, tabla o un meend cambian por la música, no por la voz. No son un diagnóstico.<br>
Los pulsos se buscan con correlación cruzada a partir de la altura mostrada. Periodos de 0.0001 a 0.02 s, factor de periodo 1.3 y de amplitud 1.6, los valores iniciales de Praat.<br>
Procedencia: traducción a Rust de Praat 7.0.04, de Paul Boersma y David Weenink. GPL-3.0-or-later.</small>`;
  const first = document.querySelector('section');
  first ? first.after(box) : document.body.append(box);

  let token = 0, result = null, start = 0;
  const msg = (s, bad) => { $('vzMsg').textContent = s; $('vzMsg').style.color = bad ? '#ffb4a8' : '#f2b04a'; };
  const reset = () => { token++; result = null; $('vzOut').hidden = true; $('vzRun').disabled = false; msg('Analiza un audio arriba y pulsa Medir el tramo.'); };
  const show = (v, scale, unit, d = 4) => v == null ? 'indefinido' : `${+(v * scale).toPrecision(d)} ${unit}`;

  function points() {
    const d = result, out = [];
    if ($('vzView').value === 'formants') d.formants?.frames.forEach((f, i) => f.forEach((p, k) => out.push([d.formants.x1 + i * d.formants.dx, p[0], k])));
    else { const c = d[$('vzView').value]; c?.values.forEach((v, i) => { if (v != null) out.push([c.x1 + i * c.dx, v, 0]); }); }
    return out;
  }
  function paint() {
    const c = $('vzCv'), w = c.clientWidth, h = c.clientHeight, r = devicePixelRatio, x = c.getContext('2d');
    if (!result || !w) return;
    c.width = w * r; c.height = h * r; x.scale(r, r);
    const list = points(), end = result.duration;
    x.font = '14px "Segoe UI"'; x.fillStyle = '#cfb3c1'; x.strokeStyle = '#5b3a4f';
    if (!list.length) { x.textAlign = 'center'; x.fillText('No hay valores en este tramo', w / 2, h / 2); return; }
    let lo = Infinity, hi = -Infinity;
    for (const p of list) { lo = Math.min(lo, p[1]); hi = Math.max(hi, p[1]); }
    const pad = (hi - lo) * .05 || 5; lo -= pad; hi += pad;
    const X = t => L + t / end * (w - L - R), Y = v => T + (hi - v) / (hi - lo) * (h - T - B);
    x.textAlign = 'right';
    for (const [v, s] of ticks(lo, hi, 6)) { x.fillText(s, L - 8, Y(v) + 5); x.strokeRect(L, Y(v), w - L - R, 0); }
    x.textAlign = 'center';
    for (const [t, s] of ticks(start, start + end, 8)) { x.fillText(s, X(t - start), h - 26); x.strokeRect(X(t - start), T, 0, h - T - B); }
    x.fillText('Tiempo (s)', w / 2, h - 6);
    const colours = ['#f2b04a', '#7fd1c7', '#ff9d8a', '#c5a3ff', '#9fd67a'];
    for (const [t, v, k] of list) { x.fillStyle = colours[k % 5]; x.fillRect(X(t) - 1, Y(v) - 1, 2.5, 2.5); }
  }

  $('file').addEventListener('change', reset);
  $('vzForm').addEventListener('input', reset);
  $('vzView').onchange = paint;
  new ResizeObserver(paint).observe($('vzCv'));

  $('vzForm').onsubmit = async e => {
    e.preventDefault();
    reset();
    if (!buf || !data) return msg('Primero elige un audio arriba y pulsa Analizar.', true);
    const id = token, fs = buf.sampleRate, channels = buf.numberOfChannels, [a, z] = sel ?? view;
    const from = Math.max(0, Math.round(a * fs)), n = Math.min(buf.length - from, Math.round((z - a) * fs), Math.floor(60 * fs));
    if (n < 1) return msg('El tramo está vacío.', true);
    const pcm = new Float32Array(n * channels);
    for (let c = 0; c < channels; c++) pcm.set(buf.getChannelData(c).subarray(from, from + n), c * n);
    const q = new URLSearchParams({fs, channels, method: $('vzMethod').value, floor: $('vzFloor').value, ceiling: $('vzCeil').value, formant: $('vzFormant').value});
    $('vzRun').disabled = true; msg('Midiendo…');
    try {
      const r = await fetch('/voz?' + q, {method: 'POST', body: pcm.buffer}).catch(() => { throw Error('Sin conexión con el motor.'); });
      if (!r.ok) throw Error(await r.text() || `Error ${r.status} del motor.`);
      const d = await r.json();
      if (id !== token) return;
      result = d; start = from / fs;
      const j = d.jitter, s = d.shimmer, st = d.pitch_stats, sp = d.spectrum;
      const rows = [
        ['Altura mediana', show(st.median, 1, 'Hz', 6), 'La mitad de los cuadros sonoros quedan por debajo'],
        ['Altura, del 10 % al 90 %', st.p10 == null ? 'indefinido' : `${st.p10.toFixed(2)} – ${st.p90.toFixed(2)} Hz`, 'Zona donde se mueve casi toda la melodía'],
        ['Cuadros con altura', `${d.voiced} de ${d.frames}`, 'El resto se considera sordo o silencio'],
        ['Pulsos', d.pulses.length, 'Ciclos localizados en la onda'],
        ['Jitter local · RAP · PPQ5', [j.local, j.rap, j.ppq5].map(v => show(v, 100, '%')).join(' · '), 'Variación de la duración de los ciclos'],
        ['Jitter absoluto · DDP', `${show(j.local_absolute, 1e6, 'µs')} · ${show(j.ddp, 100, '%')}`, 'Lo mismo en microsegundos, y tres veces el RAP'],
        ['Shimmer local · en dB', `${show(s.local, 100, '%')} · ${show(s.local_db, 1, 'dB')}`, 'Variación de la fuerza de los ciclos'],
        ['Shimmer APQ3 · APQ5 · APQ11 · DDA', [s.apq3, s.apq5, s.apq11, s.dda].map(v => show(v, 100, '%')).join(' · '), 'Comparada con 3, 5 y 11 ciclos vecinos'],
        ['Armonicidad media', show(d.hnr, 1, 'dB'), 'Más alta: sonido más periódico; más baja: más ruido'],
        ['CPPS', show(d.cpps.robust, 1, 'dB'), 'Claridad del tono en el cepstro, ajuste Robust'],
        ['CPPS, mediana completa', show(d.cpps.exact, 1, 'dB'), 'Ajuste Robust slow exacto; Praat puede dar otro valor y cambiar entre ejecuciones'],
        ...d.formant_stats.slice(0, 4).map((f, i) => [`Formante F${i + 1}, mediana`, f.median == null ? 'indefinido' : `${f.median.toFixed(0)} Hz (ancho ${f.bandwidth.toFixed(0)} Hz)`, 'Resonancia, no nota']),
        ['Centro del espectro · desviación', `${show(sp.cog, 1, 'Hz', 5)} · ${show(sp.sd, 1, 'Hz', 5)}`, 'Brillo general del sonido'],
        ['Asimetría · curtosis del espectro', `${show(sp.skew, 1, '')} · ${show(sp.kurt, 1, '')}`, 'Forma del reparto de energía'],
      ];
      $('vzTable').tBodies[0].replaceChildren(...rows.map(cells => {
        const tr = document.createElement('tr');
        for (const v of cells) { const td = tr.insertCell(); td.textContent = v; td.style.cssText = 'padding:6px 12px 6px 0;border-top:1px solid #5b3a4f'; }
        return tr;
      }));
      $('vzOut').hidden = false;
      $('vzPulses').disabled = !d.pulses.length; $('vzAmps').disabled = !d.amplitudes.length;
      paint();
      msg(`Tramo de ${start.toFixed(3)} a ${(start + d.duration).toFixed(3)} s · canales: ${channels} · ${fs} Hz` + (z - a > 60.001 ? ' · solo los primeros 60 s' : ''));
    } catch (err) { if (id === token) msg(err.message, true); }
    finally { if (id === token) $('vzRun').disabled = false; }
  };
  const send = (field, text, label) => {
    $(field).value = text;
    $(field).dispatchEvent(new Event('input', {bubbles: true}));
    $(field).scrollIntoView({block: 'center'});
    msg(label);
  };
  $('vzPulses').onclick = () => {
    $('jtXmin').value = start; $('jtXmax').value = start + result.duration;
    send('jtText', result.pulses.map(t => t + start).join('\n'), 'Pulsos copiados en la sección de jitter.');
  };
  $('vzAmps').onclick = () => send('shText', result.amplitudes.map(([t, v]) => `${t + start}, ${v}`).join('\n'), 'Amplitudes copiadas en la sección de shimmer.');
  $('vzCsv').onclick = () => {
    const v = $('vzView').value, a = document.createElement('a');
    const head = {pitch: 'tiempo_s,altura_Hz', harmonicity: 'tiempo_s,armonicidad_dB', formants: 'tiempo_s,formante,frecuencia_Hz'}[v];
    a.href = URL.createObjectURL(new Blob([head + '\n', ...points().map(([t, y, k]) => v === 'formants' ? `${t + start},${k + 1},${y}\n` : `${t + start},${y}\n`)]));
    a.download = {pitch: 'altura.csv', harmonicity: 'armonicidad.csv', formants: 'formantes.csv'}[v]; a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  };
  reset();
})();
