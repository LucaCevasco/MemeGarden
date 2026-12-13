const element = id => document.getElementById(id);
const percentage = value => `${(value * 100).toFixed(1)}%`;
const display = value => typeof value === 'number' ? value.toFixed(3) : value.replaceAll('_', ' ');
const row = (name, value) => `<div class="line">${name}<b>${value}</b></div>`;
const tone = kind => kind === 'cooperative' ? 'coop' : kind === 'aggressive' ? 'aggr' : '';

function describe(value) {
  if (typeof value === 'string') return display(value);
  const [[key, target]] = Object.entries(value);
  return `${key} ${typeof target === 'string' ? target : '#' + [target].flat()[0]}`;
}

function decisionText(agent, view) {
  const decision = agent.last_decision;
  if (!decision) return '<p>No decision yet.</p>';
  const variant = view.last_rules[agent.id];
  const source = variant != null ? `<button data-variant="${variant}">Meme #${variant} ↗</button>` : `<b>${describe(decision.source)}</b>`;
  return `<strong>${describe(decision.action)}</strong> · ${agent.action_succeeded ? 'executed' : 'not executed'}
    <div class="line">Winning proposal ${source}</div>
    ${row('Action probability', percentage(decision.probability))}
    ${row('Without meme votes', percentage(decision.without_memes))}
    <small>Same choice of action type, not necessarily the same target.</small>`;
}

export function inspect(view, selected, stack) {
  const agent = view.agents.find(candidate => candidate.id === selected);
  element('follow').hidden = !agent;
  element('subject').textContent = 'Agent inspector';
  if (!agent) {
    element('details').innerHTML = `<h2>${selected == null ? 'Select an organism' : `Agent #${selected} is absent`}</h2><p>Pick a living agent or rewind the world.</p>`;
    return;
  }
  const life = agent.experience;
  const rules = agent.inventory.map(meme => {
    const teacher = view.teachers[meme.id];
    const variant = view.variants[meme.id];
    return `<button class="rule ${tone(meme.kind)}" data-variant="${variant}">#${variant} · ${display(meme.effect)} → ${display(meme.target)} ↗
      <small>When: ${display(meme.trigger)}<br>Strength ${display(meme.strength)} · spread ${percentage(meme.transmissibility)} · cost ${display(meme.cognitive_cost)}<br>${meme.acquired_via}${teacher != null ? ` from #${teacher}` : ''}</small></button>`;
  }).join('');
  const memory = [['Last helper', life.last_helper], ['Last attacker', life.last_attacker], ['Last teacher', life.last_teacher]]
    .filter(([, peer]) => peer != null).map(([name, peer]) => row(name, `#${peer}`)).join('');
  element('details').innerHTML = `<section><h2>Agent #${agent.id}</h2>
    <p>Age ${agent.age} · Generation ${life.generation} · (${agent.position.x}, ${agent.position.y})</p>
    ${stack > 1 ? `<p>${stack} here · click again to cycle</p>` : ''}
    ${row('Energy', `${agent.energy.toFixed(1)} / ${view.max_energy}`)}
    <meter value="${agent.energy}" max="${view.max_energy}" aria-label="Energy"></meter>
    ${row('Traits', agent.traits.join(', ') || 'none')}
    ${row('Parents', agent.parents?.map(id => '#' + id).join(' + ') ?? 'founder')}</section>
    <section><h3>Last decision · why?</h3>${decisionText(agent, view)}</section>
    <section><h3>Carried memes · ${agent.inventory.length}</h3>${rules || '<p>No memes carried.</p>'}</section>
    <section><h3>Lifetime</h3>${row('Shares / attacks', `${life.shares} / ${life.attacks}`)}
    ${row('Children', life.offspring)}${row('Horizontal transfers', life.spreads)}${memory}</section>`;
}

function node(branch, current = false) {
  return `<button class="rule ${tone(branch.meme.kind)}" aria-pressed="${current}" data-variant="${branch.id}">
    #${branch.id} · ${display(branch.meme.effect)}<small>${branch.origin}<br>${branch.carriers ? `${branch.carriers} living` : `Extinct · ${branch.extinct}`}</small></button>`;
}

export function drawEdges() {
  const graph = element('pedigree');
  const focus = graph.querySelector('[aria-pressed=true]');
  if (!focus || !graph.offsetWidth) return;
  const bounds = graph.getBoundingClientRect();
  const center = focus.getBoundingClientRect();
  const middle = center.top - bounds.top + center.height / 2;
  const paths = [];
  for (const relative of graph.querySelectorAll('[aria-pressed=false]')) {
    const rect = relative.getBoundingClientRect();
    const column = relative.parentNode.getBoundingClientRect();
    const endY = rect.top + rect.height / 2;
    if (endY < column.top || endY > column.bottom) continue;
    const parent = rect.left < center.left;
    const start = (parent ? center.left : center.right) - bounds.left;
    const end = (parent ? rect.right : rect.left) - bounds.left;
    const bend = (start + end) / 2;
    paths.push(`<path d="M${start} ${middle} C${bend} ${middle},${bend} ${endY - bounds.top},${end} ${endY - bounds.top}"/>`);
  }
  graph.querySelector('svg').innerHTML = paths.join('');
}

export function directory(branches, selected) {
  const query = element('find').value.toLowerCase().trim();
  const filter = element('scope').value;
  const matches = Object.values(branches).filter(branch => {
    if (filter === 'Living' && !branch.carriers) return false;
    if (filter === 'Extinct' && branch.carriers) return false;
    if (filter === 'Fusions' && branch.origin !== 'Fusion') return false;
    return `#${branch.id} ${branch.rule} ${branch.origin} ${branch.meme.kind}`.toLowerCase().includes(query);
  }).sort((first, second) => second.carriers - first.carriers || second.born - first.born);
  const list = element('directory');
  list.innerHTML = `<small>${matches.length} variants · most carriers first · unchanged copies grouped</small><br>`;
  let offset = 0;
  function page() {
    const items = matches.slice(offset, offset + 100);
    list.insertAdjacentHTML('beforeend', items.map(branch => `<button data-variant="${branch.id}" class="${tone(branch.meme.kind)}" aria-pressed="${branch.id === selected}">#${branch.id} · ${display(branch.meme.effect)} · ${branch.carriers || '†'}</button>`).join(''));
    offset += items.length;
    if (offset < matches.length) {
      const more = document.createElement('button');
      more.textContent = 'Show more';
      more.onclick = () => { more.remove(); page(); };
      list.append(more);
    }
  }
  page();
}

export function pedigree(branches, selected) {
  const all = Object.values(branches);
  const branch = branches[selected] ?? all.sort((first, second) => second.carriers - first.carriers)[0];
  const graph = element('pedigree');
  element('subject').textContent = 'Variant inspector';
  element('follow').hidden = true;
  if (!branch) {
    graph.innerHTML = '<p style="grid-column:1/-1">No memes have appeared in this world.</p>';
    element('details').innerHTML = '<p>Try the Parasitic memes preset to see mutation and fusion.</p>';
    directory(branches, null);
    return null;
  }
  const parents = branch.parents.map(id => branches[id]);
  const children = all.filter(candidate => candidate.parents.includes(branch.id)).sort((first, second) => second.peak - first.peak);
  graph.innerHTML = `<svg aria-hidden="true" fill="none" stroke="#689d93" stroke-width="1.5"></svg>
    <div><small>Parents</small>${parents.map(parent => node(parent)).join('') || '<p>Root</p>'}</div>
    <div>${node(branch, true)}</div>
    <div><small>Children · ${children.length}</small>${children.map(child => node(child)).join('') || '<p>None yet</p>'}</div>`;
  graph.lastElementChild.onscroll = drawEdges;
  drawEdges();
  directory(branches, branch.id);
  const meme = branch.meme;
  const differences = parents.map(parent => {
    const changes = ['effect', 'trigger', 'target', 'strength', 'transmissibility', 'mutation_rate', 'cognitive_cost']
      .filter(key => meme[key] !== parent.meme[key])
      .map(key => `${display(key)}: ${display(parent.meme[key])} → ${display(meme[key])}`);
    return `<p>From #${parent.id}<br>${changes.join('<br>') || 'No parameter change'}</p>`;
  }).join('');
  element('details').innerHTML = `<section><h2 class="${tone(meme.kind)}">Variant #${branch.id}</h2><strong>${branch.rule}</strong>
    <p>${branch.origin} · ${meme.kind}</p>${row('First seen', branch.born)}${row('Extinct', branch.extinct ?? 'not yet')}
    ${row('Carriers / peak', `${branch.carriers} / ${branch.peak}`)}${row('Transmissibility', percentage(meme.transmissibility))}
    ${row('Strength', display(meme.strength))}${row('Cognitive cost', display(meme.cognitive_cost))}
    <button class="rule" id="locate">${branch.carriers ? 'Highlight carriers on map' : 'Go to first appearance'} ↗</button>
    ${branch.carriers && branch.born ? '<button class="rule" id="origin">Jump to first appearance</button>' : ''}
    ${!branch.peak ? '<p>This variant did not survive a full step.</p>' : ''}</section>
    <section><h3>Executed from this rule</h3>${row('Shares / attacks', `${branch.shares} / ${branch.attacks}`)}
    <small>Winning proposals across copies, not a causal estimate.</small></section>
    ${differences ? `<section><h3>What changed?</h3>${differences}</section>` : ''}`;
  return branch.id;
}
