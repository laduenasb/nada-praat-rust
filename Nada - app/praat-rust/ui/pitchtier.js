(() => {
  const box = document.createElement('section');
  box.id = 'pitchtier';
  box.innerHTML = `<h2>PitchTier: de la curva de altura a los pulsos</h2>
<p><small>Convierte una curva de frecuencia (PitchTier) en los instantes donde comienza cada ciclo (PointProcess). Escribe un punto por línea: tiempo en segundos y frecuencia en Hz, con punto decimal y separados por un espacio, tabulador o punto y coma.</small></p>
<form id="ptForm" novalidate>
<label style="flex-basis:100%">Curva: tiempo (s) y frecuencia (Hz)<textarea id="ptText" rows="6" spellcheck="false" placeholder="0.00 220&#10;0.50 246.9&#10;1.00 220" style="display:block;width:100%;margin:4px 0 0;padding:10px;background:#321c2b;color:#f7ecef;border:1px solid #7a5269;border-radius:8px;font:14px/1.5 Consolas,monospace;resize:vertical"></textarea></label>
<label>Dominio: inicio (s)<input id="ptXmin" type="number" step="any" value="0"></label>
<label>Dominio: final (s)<input id="ptXmax" type="number" step="any" placeholder="último punto"></label>
<button id="ptRun">Convertir en pulsos</button></form>
<p id="ptMsg" role="status"></p>
<div id="ptOut" hidden><div class="bar"><button id="ptSend" type="button">Enviar a jitter</button><button id="ptSave" type="button">Exportar PointProcess</button></div>
<label style="display:block;margin:12px 0">PointProcess resultante<textarea id="ptResult" rows="8" readonly spellcheck="false" style="display:block;width:100%;margin-top:4px;padding:10px;background:#321c2b;color:#f7ecef;border:1px solid #7a5269;border-radius:8px;font:14px/1.5 Consolas,monospace;resize:vertical"></textarea></label></div>
<small>Entre puntos la frecuencia cambia en línea recta. Antes del primero y después del último se mantiene constante hasta los extremos del dominio. El primer pulso aparece cuando se completa medio ciclo desde el inicio. Si dos puntos comparten tiempo, vale el primero.<br>
La conversión no distingue silencios: también coloca pulsos en los huecos de la curva. Los pulsos son ideales, calculados a partir de la altura. El jitter que se mida con ellos refleja la forma de la curva y no la irregularidad de la voz grabada. Límite de este módulo: 200 000 pulsos.<br>
Procedencia: traducción a Rust de fon/PitchTier_to_PointProcess.cpp de Praat 7.0.04, de Paul Boersma. GPL-3.0-or-later.</small>`;
  [...document.querySelectorAll('section')].pop().after(box);

  let token = 0, result = null;
  const msg = (s, bad) => { $('ptMsg').textContent = s; $('ptMsg').style.color = bad ? '#ffb4a8' : '#f2b04a'; };
  const reset = (s = 'Escribe la curva y pulsa Convertir en pulsos.') => {
    token++; result = null; $('ptOut').hidden = true; $('ptResult').value = ''; $('ptRun').disabled = false; msg(s);
  };
  const field = id => $(id).value === '' ? '' : String(+$(id).value);
  const seconds = v => `${+v.toFixed(6)} s`;
  box.addEventListener('input', () => reset());

  $('ptForm').onsubmit = async e => {
    e.preventDefault();
    reset();
    const id = token;
    for (const [k, name] of [['ptXmin', 'inicio'], ['ptXmax', 'final']])
      if ($(k).validity.badInput) return msg(`El ${name} del dominio no es un número.`, true);
    $('ptRun').disabled = true;
    msg('Calculando…');
    try {
      const q = new URLSearchParams({xmin: field('ptXmin'), xmax: field('ptXmax')});
      const r = await fetch('/pitchtier?' + q, {method: 'POST', body: $('ptText').value})
        .catch(() => { throw Error('Sin conexión con el motor.'); });
      if (!r.ok) throw Error(await r.text() || `Error ${r.status} del motor.`);
      const d = await r.json();
      if (id !== token) return;
      result = d;
      $('ptResult').value = d.text;
      $('ptOut').hidden = false;
      $('ptSend').disabled = !d.pulses;
      const parts = [`${d.pulses} pulsos`, `${d.points} puntos en la curva`, `dominio ${d.xmin}–${d.xmax} s`];
      if (d.pulses) parts.push(`primero ${seconds(d.first)}, último ${seconds(d.last)}`);
      if (d.ignored) parts.push(`${d.ignored} puntos ignorados por tiempo repetido`);
      if (d.outside) parts.push(`${d.outside} pulsos fuera del dominio, porque la curva tiene puntos fuera de él`);
      msg(parts.join(' · '));
    } catch (err) { if (id === token) msg(err.message, true); }
    finally { if (id === token) $('ptRun').disabled = false; }
  };

  $('ptSend').onclick = () => {
    if (!result) return;
    $('jtFile').value = '';
    $('jtText').value = result.text;
    $('jtText').dispatchEvent(new Event('input', {bubbles: true}));   // descarta el resultado anterior de jitter
    $('jtMsg').textContent = `${result.pulses} pulsos recibidos de la curva. Revisa los parámetros y pulsa Medir jitter.`;
    $('jtForm').scrollIntoView({block: 'center'});
    $('jtRun').focus({preventScroll: true});
  };
  $('ptSave').onclick = () => {
    if (!result) return;
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([result.text], {type: 'text/plain'}));
    a.download = 'curva.PointProcess'; a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  };

  // Curva enviada por otra sección: detail {points: [[tiempo, hz]], xmin, xmax}.
  window.addEventListener('nada-pitchtier', e => {
    const {points, xmin, xmax} = e.detail ?? {};
    const valid = Array.isArray(points) && points.length
      && points.every(p => Array.isArray(p) && Number.isFinite(p[0]) && Number.isFinite(p[1]));
    if (valid) {
      $('ptText').value = points.map(([t, hz]) => `${t} ${hz}`).join('\n');
      $('ptXmin').value = Number.isFinite(xmin) ? xmin : 0;
      $('ptXmax').value = Number.isFinite(xmax) ? xmax : '';
      reset(`Curva recibida: ${points.length} puntos. Pulsa Convertir en pulsos.`);
    } else msg('La curva recibida no contiene puntos válidos. Se conserva la anterior.', true);
    box.scrollIntoView({block: 'start'});
  });
  reset();
})();
