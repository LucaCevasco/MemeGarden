import { drawWorld, drawHistory, legends, viewBox } from './map.js';
import { inspect, pedigree, drawEdges, directory } from './tree.js';

const element = id => document.getElementById(id);
const worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' });
const camera = { x: 0, y: 0, zoom: 1 };
let frame, branches, timer;
let selected = null, variant = null, highlight = null;
let active = 'base';
let following = false, playing = false, browsing = false;
let pending = 0, furthest = 0, landmarks = [];
const view = () => frame[active];
const agent = () => view().agents.find(candidate => candidate.id === selected);
const inhabitants = (col, row) => view().agents.filter(item => item.position.x === col && item.position.y === row);

function send(command, value) {
  pending++;
  worker.postMessage({ command, value, preset: element('preset').selectedIndex, seed: element('seed').valueAsNumber });
}

function fail(message) {
  play(false);
  element('status').hidden = false;
  element('status').textContent = `Simulation error: ${message}. Reload to try again.`;
}

worker.onerror = event => fail(event.message || 'Cannot load the worker');
worker.onmessage = ({ data }) => {
  if (data.command === 'story') {
    if (data.id !== selected || data.world !== active || data.tick !== view().now.tick || browsing) return;
    element('story').innerHTML = data.events ? `<h3>Recent events · jump to step</h3>${data.events.map(([tick, event]) => `<button class="rule" data-time="${tick}">${tick} · ${event}</button>`).join('')}` : '';
    return;
  }
  pending--;
  if (data.error) return fail(data.error);
  if (data.tree) {
    if (browsing) {
      branches = data.tree;
      variant = pedigree(branches, variant);
    }
    return;
  }
  frame = data.frame;
  if (!frame.alternate && active === 'alternate') switchWorld('base');
  const tick = frame.base.now.tick;
  if (tick >= furthest) {
    furthest = tick;
    if (landmarks.length !== frame.landmarks.length || !tick) {
      landmarks = frame.landmarks;
      element('events').innerHTML = '<option value="">Landmarks</option>' + landmarks.map(([step, label]) => `<option value="${step}">${step} · ${label}</option>`).join('');
    }
  }
  if (selected == null) selected = (view().agents.find(item => item.inventory.length) ?? view().agents[0])?.id;
  if (tick >= frame.limit || (!frame.base.now.population && !frame.alternate?.now.population)) play(false);
  element('status').hidden = true;
  document.querySelector('main').hidden = false;
  render();
};

function play(run) {
  playing = run;
  clearInterval(timer);
  element('play').textContent = run ? 'Ⅱ Pause' : '▶ Play';
  if (run) {
    showWorld();
    const speed = Number(element('speed').value);
    const count = Math.ceil(speed / 30);
    timer = setInterval(() => { if (!pending) send('step', count); }, 1000 * count / speed);
  }
}

function switchWorld(key) {
  if (active !== key) {
    active = key;
    highlight = variant = null;
  }
}

function restart(event) {
  event?.preventDefault();
  play(false);
  active = 'base';
  variant = highlight = selected = null;
  following = browsing = false;
  furthest = 0;
  landmarks = [];
  camera.zoom = 1;
  element('find').value = '';
  element('scope').selectedIndex = 0;
  send('new');
}

function showWorld() {
  browsing = false;
  if (frame) render();
}

function showTree(id) {
  play(false);
  variant = id;
  if (!browsing) {
    browsing = true;
    branches = null;
    render();
    send('tree', active === 'alternate');
  } else if (branches) variant = pedigree(branches, id);
}

function seek(tick) {
  play(false);
  showWorld();
  send('seek', Math.max(0, Math.min(frame.limit, Math.round(tick))));
}

function navigate(event) {
  const button = event.target.closest('button');
  if (!button) return;
  if (button.dataset.time != null) return seek(Number(button.dataset.time));
  if (button.dataset.variant != null) return showTree(Number(button.dataset.variant));
  if (button.id === 'clear') {
    highlight = null;
    render();
  }
  if (button.id === 'locate' || button.id === 'origin') {
    const branch = branches[variant];
    highlight = variant;
    selected = null;
    following = false;
    camera.zoom = 1;
    if (!branch.carriers || button.id === 'origin') {
      if (frame.fork != null && branch.born < frame.fork) switchWorld('base');
      highlight = branch.id;
      seek(branch.born);
    } else showWorld();
  }
}

function compare() {
  const original = frame.base.now;
  const alternate = frame.alternate.now;
  const mean = value => value == null ? '—' : value.toFixed(3);
  const metrics = [['Population', 'population'], ['Cooperative carriers', 'cooperative'], ['Aggressive carriers', 'aggressive'], ['Shares this step', 'shares'], ['Attacks this step', 'attacks'], ['Living variants', 'diversity'], ['Mean transmissibility', 'transmissibility']];
  element('comparison').innerHTML = `<table><thead><tr><th>Fork at ${frame.fork}</th><th>Original</th><th>Alternate</th></tr></thead><tbody>${metrics.map(([name, key]) => {
    const format = key === 'transmissibility' ? mean : String;
    return `<tr><th>${name}</th><td>${format(original[key])}</td><td>${format(alternate[key])}</td></tr>`;
  }).join('')}</tbody></table><small>One paired run, not a statistical test. Seeking before step ${frame.fork} removes the fork.</small>`;
  if (frame.alternate.fertile_west != null) {
    element('comparison').insertAdjacentHTML('afterbegin', `<p>${frame.alternate.crossings} crossings at the central bridge. The green patch changes banks every 100 steps.</p>`);
  }
}

function paint() {
  if (!frame) return;
  if (browsing) drawEdges();
  else {
    if (following && agent()) {
      camera.x = agent().position.x + .5;
      camera.y = agent().position.y + .5;
    }
    const layer = element('layer').value;
    element('legend').innerHTML = legends[layer];
    element('fit').textContent = `${camera.zoom.toFixed(1)}×`;
    for (const [key, canvas] of [['base', 'map'], ['alternate', 'alternate']]) {
      if (frame[key]) drawWorld(element(canvas), frame[key], camera, layer, active === key ? selected : null, active === key ? highlight : null);
    }
  }
  drawHistory(element('chart'), frame);
}

function render() {
  const now = view().now;
  const comparing = !!frame.alternate;
  element('world').setAttribute('aria-pressed', !browsing);
  element('tree').setAttribute('aria-pressed', browsing);
  element('field').hidden = browsing;
  element('family').hidden = !browsing;
  element('story').hidden = browsing || selected == null;
  element('scenario').disabled = comparing || browsing;
  element('fork').disabled = browsing || (!comparing && now.tick === frame.limit);
  element('fork').textContent = comparing ? 'End fork' : '⑂ Fork';
  element('other').hidden = element('baseLabel').hidden = element('comparison').hidden = !comparing;
  element('clock').textContent = `Step ${now.tick}`;
  element('scrub').max = Math.max(1, furthest);
  element('scrub').disabled = !furthest;
  element('scrub').value = now.tick;
  for (const control of ['play', 'step', 'skip']) element(control).disabled = now.tick === frame.limit;
  element('hint').textContent = comparing ? 'Original: solid · alternate: dashed · landmarks: original' : now.tick ? 'History: population, cooperative and aggressive carriers · click to rewind' : 'Click an organism · drag to pan · scroll to zoom';
  if (!browsing) {
    if (highlight != null) {
      const carriers = view().agents.filter(item => item.inventory.some(meme => view().variants[meme.id] === highlight));
      if (!carriers.some(item => item.id === selected)) selected = carriers[0]?.id ?? null;
      element('highlight').innerHTML = `#${highlight} · ${carriers.length} carriers <button id="clear">Clear highlight</button>`;
    }
    element('highlight').hidden = highlight == null;
    const current = agent();
    if (!current) following = false;
    const stack = current ? inhabitants(current.position.x, current.position.y).length : 0;
    element('follow').setAttribute('aria-pressed', following);
    element('follow').textContent = following ? 'Following' : 'Follow';
    inspect(view(), selected, stack);
    element('story').hidden = selected == null;
    if (selected != null) worker.postMessage({ command: 'story', world: active, id: selected, tick: now.tick });
    if (comparing) {
      element('baseLabel').textContent = `Original ${active === 'base' ? '· selected' : ''}`;
      element('otherLabel').textContent = `${element('scenario').selectedOptions[0].text} ${active === 'alternate' ? '· selected' : ''}`;
      element('subject').textContent = active === 'base' ? 'Original agent' : 'Alternate agent';
      compare();
    }
    const counts = [['Population', now.population], ['Cooperative', now.cooperative, 'coop'], ['Aggressive', now.aggressive, 'aggr'], ['Shares', now.shares, 'coop'], ['Attacks', now.attacks, 'aggr']];
    element('stats').innerHTML = counts.map(([name, value, tone]) => `<span class="${tone ?? ''}">${name}<b>${value}</b></span>`).join('');
  }
  paint();
}

function zoom(factor, horizontal = .5, vertical = .5) {
  const box = viewBox(view(), camera);
  camera.zoom = Math.min(10, Math.max(1, camera.zoom * factor));
  camera.x = box.left + horizontal * box.width + (.5 - horizontal) * view().width / camera.zoom;
  camera.y = box.top + vertical * box.height + (.5 - vertical) * view().height / camera.zoom;
  if (camera.zoom === 1) following = false;
  render();
}

function bindMap(canvas, key) {
  let pointer;
  const relative = event => {
    const rect = canvas.getBoundingClientRect();
    return [(event.clientX - rect.left) / rect.width, (event.clientY - rect.top) / rect.height];
  };
  canvas.onwheel = event => {
    event.preventDefault();
    zoom(event.deltaY < 0 ? 1.25 : .8, ...relative(event));
  };
  canvas.onpointerdown = event => {
    canvas.setPointerCapture(event.pointerId);
    pointer = { box: viewBox(view(), camera), start: relative(event), moved: false };
  };
  canvas.onpointermove = event => {
    if (!pointer) return;
    const { start, box } = pointer;
    const [horizontal, vertical] = relative(event);
    if (Math.hypot((horizontal - start[0]) * canvas.clientWidth, (vertical - start[1]) * canvas.clientHeight) < 4) return;
    pointer.moved = true;
    following = false;
    camera.x = box.left + (.5 + start[0] - horizontal) * box.width;
    camera.y = box.top + (.5 + start[1] - vertical) * box.height;
    paint();
  };
  canvas.onpointercancel = () => { pointer = null; };
  canvas.onpointerup = event => {
    if (!pointer) return;
    const { box, moved } = pointer;
    pointer = null;
    if (!moved) {
      switchWorld(key);
      const [horizontal, vertical] = relative(event);
      const stack = inhabitants(Math.floor(box.left + horizontal * box.width), Math.floor(box.top + vertical * box.height));
      if (stack.length) {
        highlight = null;
        selected = stack[(stack.findIndex(item => item.id === selected) + 1) % stack.length].id;
      }
    }
    render();
  };
  canvas.onkeydown = event => {
    if (!['ArrowLeft', 'ArrowRight'].includes(event.key)) return;
    event.preventDefault();
    const agents = view().agents;
    if (!agents.length) return;
    highlight = null;
    selected = agents[(agents.indexOf(agent()) + (event.key === 'ArrowRight' ? 1 : -1) + agents.length) % agents.length].id;
    render();
  };
}

bindMap(element('map'), 'base');
bindMap(element('alternate'), 'alternate');
element('setup').onsubmit = restart;
element('preset').onchange = () => element('setup').requestSubmit();
element('layer').onchange = paint;
element('world').onclick = showWorld;
element('tree').onclick = () => showTree(variant);
element('play').onclick = () => play(!playing);
element('step').onclick = () => seek(frame.base.now.tick + 1);
element('skip').onclick = () => seek(frame.base.now.tick + 100);
element('speed').onchange = () => play(playing);
element('zoomIn').onclick = () => zoom(1.5);
element('zoomOut').onclick = () => zoom(1 / 1.5);
element('fit').onclick = () => zoom(0);
element('follow').onclick = () => {
  following = !following;
  if (following) camera.zoom = Math.max(2, camera.zoom);
  render();
};
element('fork').onclick = () => {
  play(false);
  send('fork', frame.alternate ? '' : element('scenario').value);
};
element('events').onchange = event => {
  if (event.target.value !== '') seek(Number(event.target.value));
  event.target.value = '';
};
element('scrub').onpointerdown = () => play(false);
element('scrub').oninput = event => { element('clock').textContent = `Step ${event.target.value}`; };
element('scrub').onchange = event => seek(Number(event.target.value));
element('chart').onclick = event => seek(event.offsetX / element('chart').clientWidth * frame.base.now.tick);
element('find').oninput = element('scope').onchange = () => { if (branches) directory(branches, variant); };
document.addEventListener('click', navigate);
window.addEventListener('resize', paint);
window.addEventListener('keydown', event => {
  if (!frame || event.target.matches('input,select,button')) return;
  if (event.code === 'Space') {
    event.preventDefault();
    play(!playing);
  }
});
restart();
