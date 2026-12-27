// A mockup, not the feature: it redraws the built demo to show the spool in use, its three states while it prints, and
// what happens once the print is over. mockups/build.sh turns it into web/dist-demo/mock-finishing.html.
// Link straight to a state with #standard, #wobble, #scared, #super or #done.
(() => {
  const STATES = { standard: "Standard", wobble: "Wobble", scared: "Low, not printing", super: "Superpower", done: "Print done" };
  const GRAMS = { standard: 640, wobble: 24, scared: 24, super: 0, done: 0 };
  let state = location.hash.slice(1) in STATES ? location.hash.slice(1) : "standard";
  let step = "ask";
  let active = 1;
  const still = () => ["less", "none"].includes(document.documentElement.dataset.motion);

  document.head.append(Object.assign(document.createElement("style"), { textContent: `
    .bench { position: relative; }
    .bay { cursor: pointer; }
    .mk-strand { position: absolute; left: 0; top: 0; z-index: -1; overflow: visible; pointer-events: none; }
    .mk-shake { position: absolute; left: 0; top: 0; overflow: visible; pointer-events: none; }
    .mk-tube path { fill: none; stroke-linecap: butt; }
    .mk-tube .s { stroke: #000a; stroke-width: 10; }
    .mk-tube .w { stroke: #cdd3d6; stroke-width: 9.6; }
    .mk-tube .b { stroke: #888f93; stroke-width: 7.6; }
    .mk-tube .f { stroke: color-mix(in srgb, var(--f) 58%, #a4abaf); stroke-width: 4.2; }
    .mk-tube .z { stroke: #eef2f4; stroke-opacity: .16; stroke-width: 7.6; }
    .mk-tube .h { stroke: #fff; stroke-opacity: .7; stroke-width: 1.2; }
    .mk-tube .wall { opacity: .84; }
    .mk-tail { position: absolute; left: 50%; width: 4.4px; margin-left: -2.2px; pointer-events: none; background:
      linear-gradient(#000b, #0003 7px, #0000 14px calc(100% - 15px), #0005 calc(100% - 7px), #000d),
      linear-gradient(90deg, #0008, #0001 26%, #ffffff80 40%, #fff0 60%, #0007), var(--f); }
    .mk-holy .mk-tail { background: linear-gradient(#0000 calc(100% - 9px), #0009), /* lit from behind */
      linear-gradient(90deg, #0005, #0000 26%, #fff9 40%, #fff0 60%, #0004), var(--f); }
    .pic.mk-wobble .spool { will-change: translate, rotate, scale; }
    .mk-shake { display: none; fill: none; stroke-width: 1.6; stroke-linecap: round; }
    html:is([data-motion="less"], [data-motion="none"]) .mk-shake { display: block; }

    .mk-aura { position: absolute; pointer-events: none; z-index: 0 !important; }
    .pic:has(.mk-aura) { position: relative; }
    .pic:has(.mk-aura) .spool { z-index: 1; translate: 0 -9px; animation: mk-float 3.6s ease-in-out infinite alternate; }
    @keyframes mk-float { from { transform: translateY(1.5px); } to { transform: translateY(-3px); } }
    html:is([data-motion="less"], [data-motion="none"]) .pic:has(.mk-aura) .spool { animation: none; }
    #lib .shelf h2 { position: relative; z-index: 2; }
    .bays > .mk-aura { border-radius: inherit; }
    .bay.mk-holy .roll { box-shadow: 0 0 0 1px #ffeeb8, inset 0 0 9px #ffe08acc; }

    .mk-ask { display: flex; align-items: center; gap: 14px; flex-wrap: wrap; }
    .mk-ask .mk-say { flex: 1; min-width: 200px; }
    .mk-ask .mk-say b { display: block; }
    .mk-ask .btn { min-width: 112px; justify-content: center; text-align: center; }
    .mk-over .bench :is(.tapew, .live3) { visibility: hidden; }
    .mk-bar { position: fixed; z-index: 50; left: 50%; bottom: 14px; translate: -50%; display: flex; flex-wrap: wrap; justify-content: center; width: max-content; max-width: calc(100vw - 16px); gap: 8px; padding: 8px;
      border-radius: 26px; background: #d5d9e0; box-shadow: 0 6px 22px #0009; white-space: nowrap; }
  ` }));

  // ── the spool in use ──

  const svg = (name, inner) => `<svg class="${name}" width="1" height="1" aria-hidden="true">${inner}</svg>`;
  // PTFE tube: a milky wall with the filament showing through it, muted
  const tube = (d, color) =>
    `<g class="mk-tube" style="--f:${color}"><path class="s" d="${d}" transform="translate(3 7)"/><g class="wall"><path class="w" d="${d}"/>` +
    `<path class="b" d="${d}"/><path class="f" d="${d}"/><path class="z" d="${d}"/><path class="h" d="${d}" transform="translate(-1.7 -1.7)"/></g></g>`;
  const radius = grams => Math.sqrt(17 ** 2 + (45 ** 2 - 17 ** 2) * (grams / 1000));
  const setText = (el, text) => el && el.textContent.trim() !== text && (el.textContent = text);

  let drawn = "";
  const before = new Map(); // slot: how it looked
  function strand(bench, bay, roll) {
    const o = bench.getBoundingClientRect(), r = roll.getBoundingClientRect(), box = bay.getBoundingClientRect();
    const unit = bay.closest(".ams").getBoundingClientRect();
    if (box.width < 20) return;
    // PTFE wants the shortest way with the widest bend: one sweep off the nearer side of the desk
    const x = box.left + box.width / 2 - o.left, y = unit.bottom - o.top;
    const page = document.documentElement.clientWidth, toLeft = box.left + box.width / 2 < page / 2;
    const end = toLeft ? -o.left - 8 : page - o.left + 8;
    // It keeps clear of the job's label, and of a unit standing below this one
    let depth = Math.min(120, Math.max(44, Math.abs(end - x) * 0.3));
    for (const el of bench.querySelectorAll(".tape, .ams")) {
      const other = el.getBoundingClientRect(), top = other.top - unit.bottom;
      if (top > 0 && other.left - o.left < Math.max(x, end) && other.right - o.left > Math.min(x, end)) depth = Math.min(depth, top - 11);
    }
    depth = Math.max(13, depth);
    const key = [state, active, x, y, end, depth].map(v => (typeof v === "number" ? Math.round(v) : v)).join();
    if (key === drawn) return;
    drawn = key;
    bench.querySelectorAll(".mk-strand, .mk-tail").forEach(el => el.remove());
    if (state === "done") return;
    const color = getComputedStyle(roll).getPropertyValue("--c").match(/#\w{6}/)[0];
    const across = end - x;
    const d = `M${x} ${y - 14}C${x} ${y + depth * 0.62} ${x + across * 0.3} ${y + depth} ${end} ${y + depth}`;
    bench.insertAdjacentHTML("afterbegin", svg("mk-strand", tube(d, color)));
    const reach = box.height / 2 + (box.height * parseFloat(roll.style.getPropertyValue("--h"))) / 200;
    const tail = Object.assign(document.createElement("i"), { className: "mk-tail" });
    // From the roll's edge to the window's, where it passes under the front of the unit
    tail.style.cssText = `--f:${color};top:${reach}px;height:${bay.parentElement.getBoundingClientRect().bottom - box.top - reach}px`;
    bay.insertBefore(tail, bay.querySelector(".core"));
  }

  /** Little lines beside a spool, in place of the shiver when motion is reduced. */
  function shakeLines(host, w, h, color) {
    if (host.querySelector(".mk-shake")) return;
    const arcs = [-1, 1].map(s => {
      const x = s < 0 ? 0 : w;
      return `<path d="M${x + s * 2} ${h * 0.36}q${s * 5} ${h * 0.14} 0 ${h * 0.28}M${x + s * 7} ${h * 0.41}q${s * 3.5} ${h * 0.09} 0 ${h * 0.18}"/>`;
    });
    host.insertAdjacentHTML("beforeend", svg("mk-shake", arcs.join("")).replace("<svg", `<svg stroke="${color}"`));
  }

  // ── superpower: a golden aura that burns upward off the spool ──

  const FRAGMENT = `precision highp float;
    uniform vec2 size, middle, box; uniform float corner, scale, t, reach, ring;
    float hash(vec2 p) { return fract(sin(dot(p, vec2(41.3, 289.1))) * 43758.5); }
    float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
      return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y); }
    void main() {
      vec2 p = gl_FragCoord.xy / scale - middle;
      vec2 q = abs(p) - box + corner;
      float d = length(max(q, 0.)) + min(max(q.x, q.y), 0.) - corner;
      float out_ = max(d, 0.), a = atan(p.y, p.x);
      // beams, straight and soft-edged, in two layers that turn against each other
      vec2 one = vec2(cos(a + t * .13), sin(a + t * .13)), two = vec2(cos(a - t * .08), sin(a - t * .08));
      float beams = smoothstep(.42, .88, noise(one * 4.2 + 20.)) * .75 + smoothstep(.45, .9, noise(two * 8.5 + 50.)) * .5;
      float breath = .92 + .08 * sin(t * 1.7);
      float glow = exp(-out_ / (reach * .16)) * mix(.8, .5, ring) + exp(-out_ / (reach * .5)) * .22;
      float rays = beams * exp(-out_ / (reach * .55)) * mix(.85, .6, ring);
      float halo = ring * exp(-pow((d - 8.) / 1.1, 2.)) * .8;
      float light = clamp((glow + rays) * breath + halo, 0., 1.);
      vec2 edge = min(gl_FragCoord.xy / scale, size - gl_FragCoord.xy / scale);
      if (ring > 0.) light *= smoothstep(0., 16., min(edge.x, edge.y));
      vec3 color = mix(vec3(1., .74, .24), vec3(1., .97, .84), smoothstep(.35, 1., light));
      float alpha = light;
      gl_FragColor = vec4(color * alpha, alpha);
    }`;
  const auras = new Map(); // host: { canvas, draw }

  /** `whole` fills the host, as behind the spools in an AMS. Otherwise it reaches `reach` around the spool. */
  function makeAura(host, before, { cx, cy, w, h, corner, reach, whole }) {
    const pad = reach, scale = Math.min(2, devicePixelRatio || 1);
    const width = whole ? host.offsetWidth : w + pad * 2, height = whole ? host.offsetHeight : h + pad * 2;
    const canvas = Object.assign(document.createElement("canvas"), { className: "mk-aura", width: width * scale, height: height * scale });
    Object.assign(canvas.style, { left: `${whole ? 0 : cx - width / 2}px`, top: `${whole ? 0 : cy - height / 2}px`, width: `${width}px`, height: `${height}px` });
    host.insertBefore(canvas, before);
    const gl = canvas.getContext("webgl", { premultipliedAlpha: true });
    const program = gl.createProgram();
    for (const [kind, source] of [[gl.VERTEX_SHADER, "attribute vec2 a; void main() { gl_Position = vec4(a, 0, 1); }"], [gl.FRAGMENT_SHADER, FRAGMENT]]) {
      const shader = gl.createShader(kind);
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(shader));
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    gl.useProgram(program);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.bindAttribLocation(program, 0, "a");
    gl.vertexAttribPointer(gl.getAttribLocation(program, "a"), 2, gl.FLOAT, false, 0, 0);
    const at = name => gl.getUniformLocation(program, name);
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.uniform2f(at("size"), width, height);
    gl.uniform1f(at("ring"), whole ? 0 : 1);
    gl.uniform2f(at("middle"), whole ? cx : width / 2, whole ? height - cy : height / 2);
    gl.uniform2f(at("box"), w / 2, h / 2);
    gl.uniform1f(at("corner"), corner);
    gl.uniform1f(at("scale"), scale);
    gl.uniform1f(at("reach"), reach);
    const time = at("t");
    auras.set(host, { canvas, draw: t => (gl.uniform1f(time, t), gl.drawArrays(gl.TRIANGLES, 0, 3)) });
  }
  function clearAuras(keep = []) {
    for (const [host, { canvas }] of auras)
      if (!keep.includes(host) || !canvas.isConnected) (canvas.remove(), auras.delete(host));
  }
  (function frame(now) {
    for (const { draw } of auras.values()) draw(still() ? 2.4 : now / 1000);
    requestAnimationFrame(frame);
  })(0);

  // ── the wobble, and fear ──
  // Both are moved frame by frame here: as a CSS animation the wobble is choppy in Safari.
  // Fear: a low roll that isn't printing trembles harder the closer the mouse gets, and shrinks away from it ──

  const REACH = 230; // px at which it first notices the mouse
  const BURST = 1.3, EVERY = 2.8, CALM = 0.6; // seconds a shiver lasts, seconds between them, and how strong it is
  let shaky = [], afraid = [], mouse = null, last = 0;
  const nerves = new WeakMap(); // spool: { fear, phase }
  addEventListener("pointermove", e => (mouse = e.pointerType === "mouse" ? { x: e.clientX, y: e.clientY } : null));
  document.documentElement.addEventListener("pointerleave", () => (mouse = null));
  (function shake(now) {
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    for (const el of document.querySelectorAll(".mk-afraid")) if (!shaky.includes(el)) calm(el);
    for (const el of still() ? shaky.filter(calm) : shaky) {
      const n = nerves.get(el) ?? { fear: 0, phase: 0, dx: 0, dy: 0 };
      nerves.set(el, n);
      const r = (el.closest(".pic") ?? el).getBoundingClientRect(); // where it stands, not where it has shaken to
      const dx = mouse ? r.left + r.width / 2 - mouse.x : 0, dy = mouse ? r.top + r.height / 2 - mouse.y : 0;
      const away = Math.hypot(dx, dy) || 1;
      const goal = mouse && afraid.includes(el) ? Math.max(0, 1 - Math.max(0, away - 30) / REACH) ** 1.4 : 0;
      n.fear += (goal - n.fear) * Math.min(1, dt * (goal > n.fear ? 9 : 2.2)); // quick to scare, slow to settle
      if (mouse) ((n.dx = dx / away), (n.dy = dy / away));
      const u = ((now / 1000) % EVERY) / BURST;
      const shiver = u < 1 ? CALM * Math.sin(Math.PI * u ** 0.6) ** 2 : 0;
      const f = Math.max(n.fear, shiver), lean = n.fear;
      if (f < 0.02) { calm(el); continue; }
      n.phase += dt * (28 + 34 * f);
      const jitter = Math.sin(n.phase) + 0.45 * Math.sin(n.phase * 1.73 + 1);
      el.classList.add("mk-afraid");
      el.style.translate = `${(n.dx * 6 * lean + jitter * 1.6 * f).toFixed(2)}px ${(n.dy * 2.5 * lean + Math.sin(n.phase * 1.31) * 0.6 * f).toFixed(2)}px`;
      el.style.rotate = `${(jitter * 1.3 * f).toFixed(2)}deg`;
      el.style.scale = (1 - 0.06 * lean).toFixed(3);
    }
    requestAnimationFrame(shake);
  })(0);
  function calm(el) {
    if (!el.classList.contains("mk-afraid")) return;
    el.classList.remove("mk-afraid");
    el.style.translate = el.style.rotate = el.style.scale = "";
  }

  // ── putting a state on the page ──

  function spool() {
    const bench = document.querySelector(".bench"), bay = bench?.querySelectorAll(".bay")[active];
    const roll = bay?.querySelector(".roll");
    if (!roll) return;
    const size = radius(GRAMS[state]), tag = bench.querySelectorAll(".tag")[active];
    if (!before.has(active)) before.set(active, [roll.style.getPropertyValue("--h"), tag.querySelector(".g").textContent.trim()]);
    for (const [i, [h, g]] of before)
      if (i !== active) {
        bench.querySelectorAll(".bay")[i].querySelector(".roll").style.setProperty("--h", h);
        setText(bench.querySelectorAll(".tag")[i].querySelector(".g"), g);
      }
    roll.style.setProperty("--h", (size * 2).toFixed(1));
    setText(tag.querySelector(".g"), `${GRAMS[state]} g`);
    const printing = state === "scared" ? bench.querySelectorAll(".bay")[active === 3 ? 0 : 3] : bay;
    if (printing.querySelector(".roll")) strand(bench, printing, printing.querySelector(".roll"));

    const slot = `slot ${active + 1}`;
    const item = [...document.querySelectorAll("#lib .item")].find(i => i.querySelector(".where")?.textContent.includes(slot));
    const pic = item?.querySelector(".pic"), art = pic?.querySelector(".spool");
    if (art) {
      art.querySelector("i").style.setProperty("--r", size.toFixed(1));
      setText(item.querySelector(".num"), `${GRAMS[state]} g`);
      item.style.visibility = state === "done" && step === "done" ? "hidden" : "";
    }
    const low = state === "wobble" || state === "scared";
    shaky = low && art ? [art] : [];
    afraid = state === "scared" ? [art].filter(Boolean) : [];
    for (const el of document.querySelectorAll(".mk-wobble")) if (!low || el !== pic) el.classList.remove("mk-wobble");
    document.querySelectorAll(".mk-shake").forEach(el => !low && el.remove());
    const box = bay.getBoundingClientRect(), a = art?.getBoundingClientRect(), p = pic?.getBoundingClientRect();
    if (low) {
      if (art) (pic.classList.add("mk-wobble"), shakeLines(art, art.offsetWidth, art.offsetHeight, "#5b6068"));
    }
    const bays = bay.parentElement, key = `${active}`;
    for (const each of bench.querySelectorAll(".bay")) each.classList.toggle("mk-holy", state === "super" && each === bay);
    if (bays.dataset.mk !== key || state !== "super") clearAuras();
    bays.dataset.mk = key;
    if (state !== "super" || box.width < 20) return;
    const b = bays.getBoundingClientRect();
    if (!auras.has(bays))
      makeAura(bays, bays.firstChild, { cx: box.left - b.left + box.width / 2, cy: box.top - b.top + box.height / 2,
        w: roll.offsetWidth, h: box.height * 0.35, corner: 3, reach: 92, whole: true });
    if (art && !auras.has(pic))
      makeAura(pic, pic.firstChild, { cx: a.left - p.left + a.width / 2, cy: a.top - p.top + a.height / 2 - 9, w: a.width, h: a.height, corner: a.width / 2, reach: 46 });
  }

  const views = {
    ask: `<span class="mk-say"><b>PLA Translucent Orange reads empty.</b>The print is done. Is this roll finished?</span>
      <button class="btn" data-mk="some">Some left</button><button class="btn go" data-mk="done">Finished</button>`,
    some: `<span class="mk-say"><b>How much is left on PLA Translucent Orange?</b>Weigh it, or take a guess.</span>
      <label>Left (g) <input type="number" style="width:90px" placeholder="0"></label>
      <button class="btn" data-mk="ask">Back</button><button class="btn go" data-mk="ask">Keep it</button>`,
    done: `<span class="mk-say"><b>PLA Translucent Orange is finished.</b>That was your last one, and none is on the way.</span>
      <button class="btn" data-mk="ask">Undo</button><button class="btn go" data-mk="ask">Buy again</button>`,
  };
  function question() {
    const lib = document.getElementById("lib"), wanted = state === "done" ? step : "";
    document.documentElement.classList.toggle("mk-over", state === "done");
    if (!lib || (lib.querySelector(".mk-ask")?.dataset.step ?? "") === wanted) return;
    lib.querySelector(".mk-ask")?.remove();
    if (!wanted) return;
    const box = Object.assign(document.createElement("div"), { className: "bnr mk-ask", innerHTML: views[step] });
    box.dataset.step = step;
    box.onclick = e => {
      const to = e.target.closest("[data-mk]")?.dataset.mk;
      if (to) ((step = to), draw());
    };
    lib.prepend(box);
  }
  function card() {
    const another = [...document.querySelectorAll("#ed .acts button")].find(b => b.textContent.startsWith("Add another"));
    if (another && !another.parentNode.querySelector(".mk-finish")) {
      const done = document.querySelector("#ed select[name=state]")?.value === "finished";
      another.insertAdjacentHTML("afterend", `<button type="button" class="btn quiet mk-finish">${done ? "Reopen" : "Mark finished"}</button>`);
    }
    for (const el of document.querySelectorAll("#lib .item .num")) if (el.textContent.trim() === "Finished") el.textContent = "Finished Dec 27";
  }

  const bar = Object.assign(document.createElement("div"), { className: "mk-bar",
    innerHTML: Object.entries(STATES).map(([id, name]) => `<button class="chip" data-state="${id}">${name}</button>`).join("") });
  document.body.append(bar);
  bar.onclick = e => {
    const to = e.target.closest("[data-state]")?.dataset.state;
    if (to) ((state = to), (step = "ask"), history.replaceState(history.state, "", "#" + to), draw());
  };
  document.addEventListener("click", e => {
    const at = [...document.querySelectorAll(".bench .bay")].indexOf(e.target.closest?.(".bay"));
    if (at >= 0) ((active = at), draw());
  });

  function draw() {
    for (const chip of bar.children) chip.setAttribute("aria-pressed", chip.dataset.state === state);
    [...document.querySelectorAll("button")].find(b => b.textContent.trim() === "Look around")?.click(); // no welcome here
    (question(), spool(), card());
  }
  setInterval(draw, 300);
})();
