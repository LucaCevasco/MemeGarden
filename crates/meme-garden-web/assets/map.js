const mint = '#75ebbe';
const rose = '#ff8878';
const violet = '#c3a3ff';
const gold = '#efcd80';
const neutral = '#9bafb6';

export const legends = {
  Memes: '<span class="coop">● Cooperative</span><span class="aggr">◆ Aggressive</span><span style="color:#c3a3ff">⬡ Other</span><span>○ None</span><span class="food">· Food</span>',
  Energy: 'Red → gold → green · fraction of energy capacity',
  Food: 'Gold cells contain food · white outlines mark agents',
  Genealogy: 'Hue by generation · lines connect living parents and children',
  Trust: 'Selected agent → trusted (green) or distrusted (red) neighbors',
  Transmission: 'Purple pulses · successful transfers in the last five steps',
  Fitness: 'Larger and brighter · more offspring over a lifetime',
  Conflict: 'Red arrows · attacks in the last five steps between survivors',
};

export function surface(canvas) {
  const { width, height } = canvas.getBoundingClientRect();
  const ratio = window.devicePixelRatio || 1;
  if (canvas.width !== Math.round(width * ratio) || canvas.height !== Math.round(height * ratio)) {
    canvas.width = Math.round(width * ratio);
    canvas.height = Math.round(height * ratio);
  }
  const pen = canvas.getContext('2d');
  pen.setTransform(ratio, 0, 0, ratio, 0, 0);
  pen.clearRect(0, 0, width, height);
  return { pen, width, height };
}

export function viewBox(view, camera) {
  const width = view.width / camera.zoom;
  const height = view.height / camera.zoom;
  const left = Math.max(0, Math.min(view.width - width, camera.x - width / 2));
  const top = Math.max(0, Math.min(view.height - height, camera.y - height / 2));
  return { left, top, width, height };
}

export function drawWorld(canvas, view, camera, layer, selection, highlight) {
  const { pen, width, height } = surface(canvas);
  const box = viewBox(view, camera);
  const cell = width / box.width;
  const locate = agent => [(agent.position.x + .5 - box.left) * cell, (agent.position.y + .5 - box.top) * cell];
  const agents = new Map(view.agents.map(agent => [agent.id, agent]));
  const chosen = agents.get(selection);
  const circle = (horizontal, vertical, radius) => {
    pen.beginPath();
    pen.arc(horizontal, vertical, radius, 0, 2 * Math.PI);
  };
  pen.strokeStyle = '#14262a';
  pen.beginPath();
  for (let col = Math.ceil(box.left); col <= box.left + box.width; col++) {
    const offset = Math.round((col - box.left) * cell) + .5;
    pen.moveTo(offset, 0);
    pen.lineTo(offset, height);
  }
  for (let row = Math.ceil(box.top); row <= box.top + box.height; row++) {
    const offset = Math.round((row - box.top) * cell) + .5;
    pen.moveTo(0, offset);
    pen.lineTo(width, offset);
  }
  pen.stroke();
  if (view.fertile_west != null) {
    const boundary = (view.width / 2 - box.left) * cell;
    const center = (Math.floor(view.height / 2) - box.top) * cell;
    const bank = (Math.floor(view.width * (view.fertile_west ? .25 : .75)) - box.left) * cell;
    const radius = Math.floor(view.height / 4);
    const half = Math.floor(view.width / 8);
    pen.fillStyle = '#a7db741d';
    pen.fillRect(bank - half * cell, center - radius * cell, (2 * half + 1) * cell, (2 * radius + 1) * cell);
    pen.fillStyle = '#65c1f7';
    pen.fillRect(boundary - 1.5, 0, 3, center - cell);
    pen.fillRect(boundary - 1.5, center + 2 * cell, 3, height - center - 2 * cell);
  }
  pen.fillStyle = layer === 'Food' ? '#e9bc59' : '#d2af69';
  for (const idx of view.food) {
    const left = (idx % view.width - box.left) * cell;
    const top = (Math.floor(idx / view.width) - box.top) * cell;
    if (layer === 'Food') pen.fillRect(left + 1, top + 1, cell - 2, cell - 2);
    else if (layer === 'Memes' || layer === 'Energy') {
      circle(left + cell / 2, top + cell / 2, Math.max(.85, cell * .085));
      pen.fill();
    }
  }
  const connect = (from, to, color, alpha = .7, progress = null) => {
    if (!from || !to) return;
    const [startX, startY] = locate(from);
    const [endX, endY] = locate(to);
    pen.save();
    pen.globalAlpha = alpha;
    pen.strokeStyle = pen.fillStyle = color;
    pen.lineWidth = Math.max(1.7, cell * .1);
    pen.beginPath();
    pen.moveTo(startX, startY);
    pen.lineTo(endX, endY);
    pen.stroke();
    if (progress !== null) {
      pen.translate(startX + (endX - startX) * progress, startY + (endY - startY) * progress);
      pen.rotate(Math.atan2(endY - startY, endX - startX));
      const size = Math.max(3, cell * .22);
      pen.beginPath();
      pen.moveTo(size, 0);
      pen.lineTo(-size, -size);
      pen.lineTo(-size, size);
      pen.fill();
    }
    pen.restore();
  };
  if (layer === 'Genealogy') {
    for (const agent of view.agents) {
      for (const parent of agent.parents ?? []) connect(agents.get(parent), agent, violet, agent === chosen || parent === selection ? 1 : .35);
    }
  }
  if (layer === 'Trust') {
    for (const [peer, value] of chosen?.trust ?? []) connect(chosen, agents.get(peer), value < 0 ? rose : mint, Math.min(1, .45 + Math.abs(value)));
  }
  const stacks = new Map();
  for (const agent of view.agents) {
    const key = agent.position.y * view.width + agent.position.x;
    if (!stacks.has(key)) stacks.set(key, []);
    stacks.get(key).push(agent);
  }
  for (const occupants of stacks.values()) {
    const carrier = highlight == null ? null : occupants.find(agent => agent.inventory.some(meme => view.variants[meme.id] === highlight));
    const agent = occupants.includes(chosen) ? chosen : carrier ?? occupants[0];
    const [centerX, centerY] = locate(agent);
    if (centerX < -cell || centerY < -cell || centerX > width + cell || centerY > height + cell) continue;
    const coop = agent.inventory.some(meme => meme.kind === 'cooperative');
    const aggr = agent.inventory.some(meme => meme.kind === 'aggressive');
    const energy = agent.energy / view.max_energy;
    const fitness = Math.min(1, agent.experience.offspring / 4);
    let color = coop ? mint : aggr ? rose : agent.inventory.length ? violet : neutral;
    if (layer === 'Energy') color = `hsl(${energy * 145} 90% 65%)`;
    if (layer === 'Genealogy') color = `hsl(${agent.experience.generation * 49 + 182} 80% 72%)`;
    if (layer === 'Fitness') color = `hsl(159 78% ${30 + 56 * fitness}%)`;
    if (layer === 'Food') color = '#fff';
    const radius = Math.max(2, cell * (layer === 'Fitness' ? .20 + fitness * .25 : .385));
    pen.save();
    pen.translate(centerX, centerY);
    pen.globalAlpha = highlight != null && !carrier ? .18 : layer === 'Memes' ? .6 + energy * .4 : 1;
    pen.fillStyle = pen.strokeStyle = color;
    pen.lineWidth = Math.max(1.25, radius * .19);
    if (coop || !agent.inventory.length) circle(0, 0, radius * .91);
    else {
      const sides = aggr ? 4 : 6;
      pen.beginPath();
      for (let index = 0; index < sides; index++) {
        const angle = 2 * Math.PI * index / sides;
        pen.lineTo(Math.cos(angle) * radius, Math.sin(angle) * radius);
      }
      pen.closePath();
    }
    if (layer !== 'Food' && (agent.inventory.length || layer !== 'Memes')) {
      pen.shadowColor = color;
      pen.shadowBlur = Math.min(12, radius * 1.25);
      pen.fill();
      pen.shadowBlur = 0;
      pen.fillStyle = '#081315';
      circle(0, 0, radius * .32);
      pen.fill();
    } else pen.stroke();
    if (agent === chosen || carrier || occupants.length > 1) {
      pen.globalAlpha = 1;
      pen.strokeStyle = agent === chosen ? '#fff' : carrier ? gold : '#809499';
      pen.lineWidth = agent === chosen ? 2 : 1;
      circle(0, 0, radius * (agent === chosen ? 1.68 : 1.3));
      pen.stroke();
      if (occupants.length > 1 && cell > 11) {
        pen.fillStyle = '#fff';
        pen.font = 'bold 11px system-ui';
        pen.fillText(occupants.length, radius, -radius);
      }
    }
    pen.restore();
  }
  for (const [tick, from, to, type] of view.links) {
    const elapsed = view.now.tick - tick;
    if ((layer === 'Transmission' && type === 'spread') || (layer === 'Conflict' && type === 'attack') || (layer === 'Memes' && type === 'spread' && elapsed < 2)) {
      connect(agents.get(from), agents.get(to), type === 'attack' ? rose : violet, 1 - elapsed / 6, .3 + elapsed * .13);
    }
  }
}

export function drawHistory(canvas, frame) {
  const { pen, width, height } = surface(canvas);
  const histories = [frame.base.history];
  if (frame.alternate) histories.push(frame.alternate.history);
  const ceiling = Math.max(1, ...histories.flat().map(point => point.population));
  const scale = width / Math.max(1, frame.base.now.tick);
  for (const [index, history] of histories.entries()) {
    pen.setLineDash(index ? [4, 4] : []);
    pen.lineWidth = 1.8;
    for (const [metric, color] of [['population', neutral], ['cooperative', mint], ['aggressive', rose]]) {
      pen.strokeStyle = color;
      pen.beginPath();
      for (const point of history) pen.lineTo(point.tick * scale, height - 3 - (height - 6) * point[metric] / ceiling);
      pen.stroke();
    }
  }
}
