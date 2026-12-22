"""Bundle every sheet in assets/ into one self-contained animation viewer: review.html"""
import base64
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

SKIP = {"table_top", "branch", "glow", "panel", "cloud_shadow", "fog"}
NAMES = ["player"] + [name for name in json.loads((ROOT / "assets" / "sheets.json").read_text()) if name != "player" and name not in SKIP]

data = {}
for name in NAMES:
    meta = json.loads((ROOT / "assets" / f"{name}.json").read_text())
    png = base64.b64encode((ROOT / "assets" / f"{name}.png").read_bytes()).decode()
    data[name] = {"src": "data:image/png;base64," + png, "frames": meta["frames"], "tags": meta["meta"]["frameTags"]}

HTML = """<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>Coffee game art review</title>
<style>
body { margin: 0; font-family: var(--font-sans, system-ui, sans-serif); color: var(--foreground, #ddd); }
.bar { display: flex; flex-wrap: wrap; gap: 8px 16px; align-items: center; margin-bottom: 12px; font-size: 14px; }
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 16px; }
.stage { display: flex; align-items: flex-end; justify-content: center; height: 250px; overflow: hidden;
  background: #708068; border-radius: var(--radius, 8px); }
canvas { image-rendering: pixelated; }
.name { font-weight: 600; margin: 8px 0 4px; font-size: 14px; }
.row { display: flex; flex-wrap: wrap; gap: 4px; align-items: center; font-size: 13px; }
button { font: inherit; font-size: 13px; padding: 4px 8px; border: 1px solid var(--border, #555); border-radius: 6px;
  background: transparent; color: inherit; cursor: pointer; }
button[aria-pressed=true] { background: var(--primary, #2f8580); color: var(--primary-foreground, #fff); }
.count { font-variant-numeric: tabular-nums; margin-left: auto; color: var(--muted-foreground, #999); }
</style></head><body>
<div class="bar">
  <button id="play" aria-pressed="true">Playing</button>
  <label>Speed <input id="speed" type="range" min="0.1" max="2" step="0.1" value="1"> <span id="sv">1.0x</span></label>
</div>
<div class="grid" id="grid"></div>
<script>
const DATA = __DATA__;
let playing = true, speed = 1;
const cards = Object.entries(DATA).map(([name, d]) => {
  const el = document.createElement('div');
  const { w, h } = d.frames[0].frame;
  const z = Math.max(1, Math.min(5, Math.floor(240 / h), Math.floor(218 / w)));
  el.innerHTML = `<div class="stage"><canvas width="${w}" height="${h}" style="width:${w * z}px;height:${h * z}px"></canvas></div>
    <div class="name">${name.replaceAll('_', ' ')}</div>
    <div class="row tags"></div>
    <div class="row" style="margin-top:4px"><button data-d="-1" aria-label="Previous frame">&#9664;</button><button data-d="1" aria-label="Next frame">&#9654;</button><span class="count"></span></div>`;
  const img = new Image(); img.src = d.src;
  const card = { d, img, tag: d.tags.at(name === 'coffee_plant' ? 1 : 0), i: d.tags.at(name === 'coffee_plant' ? 1 : 0).from, t: 0, w, h, ctx: el.querySelector('canvas').getContext('2d'), count: el.querySelector('.count') };
  const tags = el.querySelector('.tags');
  d.tags.forEach(tag => {
    const b = document.createElement('button');
    b.textContent = tag.name.replaceAll('_', ' ');
    b.setAttribute('aria-pressed', tag === card.tag);
    b.onclick = () => { card.tag = tag; card.i = tag.from; card.t = 0;
      [...tags.children].forEach(c => c.setAttribute('aria-pressed', c === b)); draw(card); };
    tags.append(b);
  });
  el.querySelectorAll('[data-d]').forEach(b => b.onclick = () => { setPlaying(false); step(card, +b.dataset.d); draw(card); });
  img.onload = () => draw(card);
  document.getElementById('grid').append(el);
  return card;
});
function step(c, n) { const len = c.tag.to - c.tag.from + 1; c.i = c.tag.from + (c.i - c.tag.from + n + len) % len; }
function draw(c) {
  c.ctx.clearRect(0, 0, c.w, c.h);
  c.ctx.drawImage(c.img, c.i * c.w, 0, c.w, c.h, 0, 0, c.w, c.h);
  c.count.textContent = `frame ${c.i - c.tag.from + 1}/${c.tag.to - c.tag.from + 1}`;
}
const play = document.getElementById('play');
function setPlaying(p) { playing = p; play.textContent = p ? 'Playing' : 'Paused'; play.setAttribute('aria-pressed', p); }
play.onclick = () => setPlaying(!playing);
document.getElementById('speed').oninput = e => { speed = +e.target.value; document.getElementById('sv').textContent = speed.toFixed(1) + 'x'; };
let last = performance.now();
requestAnimationFrame(function loop(now) {
  const dt = Math.min(100, now - last) * speed; last = now;
  if (playing) for (const c of cards) {
    c.t += dt;
    const dur = c.d.frames[c.i].duration;
    if (c.t >= dur) { c.t -= dur; step(c, 1); draw(c); }
  }
  requestAnimationFrame(loop);
});
</script></body></html>"""

(ROOT / "art" / "review.html").write_text(HTML.replace("__DATA__", json.dumps(data)))
