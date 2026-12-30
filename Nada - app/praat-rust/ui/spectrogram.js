(() => {
  const box = document.createElement('section');
  box.innerHTML = `<h2>Espectrograma</h2><div class="bar"><select id="sgWin" aria-label="Ventana" style="font:inherit;height:40px;background:#321c2b;color:inherit">
<option value="gaussian">Gaussiana<option value="hamming">Hamming<option value="hanning">Hanning<option value="bartlett">Bartlett<option value="welch">Welch<option value="square">Cuadrada</select>
<button id="sgRun">Calcular</button><button id="sgClear">Limpiar</button><span id="sgRead"></span></div>
<p id="sgMsg" role="status"></p><div style="height:350px;background:#14080f;border:1px solid #5b3a4f;border-radius:12px;overflow:hidden"><canvas id="sgCv"></canvas></div>
<small>Selección (máx. 10 s) o primeros 5 s visibles. dB relativos al pico. Haz clic para ir a ese instante.</small>`;
  document.querySelector('small').after(box);
  const c = $('sgCv'), k = c.getContext('2d'), img = document.createElement('canvas');
  let res, token = 0;
  const msg = (s, bad) => { $('sgMsg').textContent = s; $('sgMsg').style.color = bad ? '#ffb4a8' : '#f2b04a'; };
  const pw = () => c.clientWidth - L - R, ph = () => c.clientHeight - T - B;
  const X = t => L + (t - res.a) / (res.b - res.a) * pw(), Y = f => T + (1 - f / res.top) * ph();

  function render() {
    const h = c.clientHeight, r = devicePixelRatio;
    c.width = c.clientWidth * r; c.height = h * r; k.scale(r, r);
    if (!res) return;
    const {a, b, top, x1, dx, y1, dy, nt, nf} = res, x = X(a + x1 - dx / 2), y = Y(top);
    k.save(); k.rect(L, T, pw(), ph()); k.clip();
    k.drawImage(img, x, y, nt * dx / (b - a) * pw(), Y(y1 - dy / 2) - y);
    k.restore();
    k.font = '14px "Segoe UI"'; k.fillStyle = '#cfb3c1'; k.strokeStyle = '#fff2'; k.textAlign = 'right';
    for (const [f, s] of ticks(0, top, 6)) { k.fillText(s, L - 8, Y(f) + 5); k.strokeRect(L, Y(f), pw(), 0); }
    k.textAlign = 'center';
    for (const [t, s] of ticks(a, b, 8)) k.fillText(s, X(t), h - 26);
    k.fillText('Tiempo (s)', L + pw() / 2, h - 6);
    k.rotate(-Math.PI / 2); k.fillText('Frecuencia (Hz)', -h / 2, 14);
  }
  function reset(s = 'Analiza un archivo y pulsa Calcular.') {
    token++; res = null; $('sgRun').disabled = false; $('sgRead').textContent = ''; msg(s); render();
  }
  $('sgRun').onclick = async () => {
    if (!buf || !data) return msg('Primero elige un archivo y pulsa Analizar.', true);
    const [a, e] = sel || [view[0], Math.min(view[1], view[0] + 5)];
    const fs = buf.sampleRate, channels = buf.numberOfChannels, i0 = Math.round(a * fs);
    const n = Math.min(buf.length, Math.round(Math.min(e, a + 10) * fs)) - i0;
    if (n < .02 * fs) return msg('Selecciona al menos 0,02 s.', true);
    reset('Calculando…');
    const id = token;
    $('sgRun').disabled = true;
    try {
      const pcm = new Float32Array(n * channels);
      for (let i = 0; i < channels; i++) pcm.set(buf.getChannelData(i).subarray(i0, i0 + n), i * n);
      const q = new URLSearchParams({fs, channels, window: $('sgWin').value});
      const r = await fetch('/spectrogram?' + q, {method: 'POST', body: pcm})
        .catch(() => { throw Error('Sin conexión con el motor.'); });
      if (!r.ok) throw Error(await r.text() || `Error ${r.status} del motor.`);
      const d = await r.json(), {nt, nf, power} = d;
      if (id !== token) return;
      if (!(nt * nf > 0) || power?.length !== nt * nf) throw Error('Respuesta no válida del motor.');
      const max = power.reduce((m, v) => Math.max(m, v), 0);
      if (!max) throw Error('El fragmento está en silencio.');
      d.db = power.map(v => 10 * Math.log10(v / max));
      img.width = nt; img.height = nf;
      const m = img.getContext('2d'), px = m.createImageData(nt, nf);
      d.db.forEach((v, i) => {
        const p = Math.max(0, 1 + v / 60);
        px.data.set([20 + 400 * p, 8 + 245 * p * p, 15 + 110 * Math.sin(p * 4) + 200 * p ** 6, 255],
          ((nf - 1 - i % nf) * nt + Math.floor(i / nf)) * 4);
      });
      m.putImageData(px, 0, 0);
      res = {...d, a: i0 / fs, b: (i0 + n) / fs, top: d.y1 + (nf - .5) * d.dy};
      render(); msg(`${res.a.toFixed(3)}–${res.b.toFixed(3)} s${e - a > 10 ? ' · recortado a 10 s' : ''}`);
    } catch (err) { if (id === token) msg(err.message, true); }
    finally { if (id === token) $('sgRun').disabled = false; }
  };
  const clamp = v => Math.min(1, Math.max(0, v));
  const time = e => res.a + clamp((e.offsetX - L) / pw()) * (res.b - res.a);
  c.onpointermove = e => {
    if (!res) return;
    const t = time(e), f = clamp(1 - (e.offsetY - T) / ph()) * res.top;
    const i = Math.round((t - res.a - res.x1) / res.dx), j = Math.round((f - res.y1) / res.dy);
    const v = i >= 0 && i < res.nt && j >= 0 && j < res.nf ? res.db[i * res.nf + j] : NaN;
    $('sgRead').textContent = `${t.toFixed(3)} s · ${f.toFixed(0)} Hz · ${isFinite(v) ? v.toFixed(1) + ' dB' : 'sin valor'}`;
  };
  c.onclick = e => { if (res) audio.currentTime = time(e); };
  $('sgClear').onclick = () => reset();
  $('file').addEventListener('change', () => reset());
  new ResizeObserver(render).observe(c.parentNode);
  reset();
})();
