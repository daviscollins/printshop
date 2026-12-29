// A mockup, not the feature: three ways to switch desks, on the built demo. build.sh turns it into
// web/dist-demo/mock-desks.html. Link to one with #tray, #labels or #mats, and -2 or -4 for the number of printers.
// Switching slides the desk and changes only its spools, print and percentage. The tabs below stay as they are.
(() => {
  const WAYS = { tray: "Tray", labels: "Labels on the edge", mats: "Little mats" };
  const DESKS = [
    { name: "P2S", pct: 34, print: "ripple_shade", left: "1 h 3 min left", rolls: [["#f4c63a", "Sunflower Yellow"], ["#ff6a13", "Orange"], ["#f0607a", "Pink"], ["#5e43b7", "Purple"]] },
    { name: "A1 mini", pct: 71, print: "chess_bishop", left: "22 min left", rolls: [["#e8e8e4", "Ivory White"], ["#1f9e6e", "Jade"], ["#0086d6", "Cyan"], ["#33363b", "Charcoal"]] },
    { name: "X2D", pct: null, says: "Finished", rolls: [["#c12e1f", "Red"], ["#9ea2a2", "Ash Gray"], ["#8a5a3c", "Brown"], ["#00b1b7", "Turquoise"]] },
    { name: "P1S", pct: null, says: "Offline", rolls: [["#0056b8", "Cobalt Blue"], ["#f7d959", "Lemon"], ["#ffffff", "White"], ["#5b6579", "Blue Gray"]] },
  ];
  const [, w, n] = /^#(\w+)-?(\d)?/.exec(location.hash) ?? [];
  let way = w in WAYS ? w : "tray", count = Number(n) || 2, at = 0;
  const still = () => document.documentElement.dataset.motion !== "full";
  const status = d => (d.pct == null ? d.says : `${d.pct}%`);

  document.head.append(Object.assign(document.createElement("style"), { textContent: `
    .mk { font: 700 16px/1.2 var(--din); }
    .mk button { border: 0; background: none; font: inherit; color: inherit; white-space: nowrap; text-align: left; }
    .mk small { font: 500 14px/1.2 var(--din); font-variant-numeric: tabular-nums; }

    /* A: the tabs' tray, in the desk's own dark plastic */
    .mk-tray { position: relative; display: inline-grid; grid-auto-flow: column; grid-auto-columns: 1fr; margin: 0 0 22px; padding: 3px; max-width: 100%;
      border-radius: 13px; background: #0c0c0d; box-shadow: inset 0 2px 5px #000, 0 1px 0 #ffffff24; }
    .mk-tray::before { content: ""; position: absolute; inset: 3px auto 3px 3px; width: calc((100% - 6px) / var(--n)); translate: calc(var(--at) * 100%);
      transition: translate .28s cubic-bezier(.3,1.15,.4,1); border-radius: 10px;
      background: repeating-linear-gradient(#0000 0 2px, #00000012 2px 3px), linear-gradient(#55575a, #3a3b3d); box-shadow: inset 0 1px 0 #ffffff3d, 0 1px 3px #000; }
    .mk-tray button { position: relative; display: flex; gap: 10px; align-items: baseline; justify-content: center; padding: 9px 20px; color: #f3eee4; }
    .mk-tray small { color: #cfc8ba; }

    /* B: label holders screwed to the front edge */
    .mk-edge { position: relative; z-index: 4; height: 0; }
    .mk-edge .wrap { display: flex; gap: 14px; }
    .mk-edge button { width: 168px; min-width: 0; padding: 5px; border-radius: 4px; translate: 0 -19px; transition: translate .25s;
      background: linear-gradient(#c3c7cb, #83888e); box-shadow: inset 0 1px 0 #fff9, 0 3px 5px #000a; }
    .mk-edge button > span { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; padding: 6px 10px; border-radius: 1px; color: #6d624f;
      background: #cdbb95; box-shadow: inset 0 2px 3px #0005; transition: background .25s; }
    .mk-edge [aria-pressed=true] > span { background: #fbf6e8; color: #2b2419; }
    .mk-edge ~ .wall { padding-top: 44px !important; }

    /* C: each desk as a little cutting mat with its spools on it */
    .mk-mats { display: flex; gap: 14px; margin: 0 0 24px; }
    .mk-mats button { flex: 0 1 176px; min-width: 0; display: grid; gap: 7px; padding: 10px 12px; border-radius: 7px; color: #cfc8ba;
      background: repeating-linear-gradient(#ffffff12 0 1px, #0000 1px 12px), repeating-linear-gradient(90deg, #ffffff12 0 1px, #0000 1px 12px), #1b1c1e;
      box-shadow: 0 0 0 1px #ffffff2e, 0 2px 4px #000; }
    .mk-mats [aria-pressed=true] { color: #f7f2e8; background-color: #303236; box-shadow: 0 0 0 1px #ffffff80, 0 6px 9px #000; }
    .mk-mats .r { display: grid; grid-template-columns: repeat(4, 1fr); gap: 5px; }
    .mk-mats i { height: 13px; border-radius: 2px; background: linear-gradient(90deg, #0006, #0000 30%, #fff5 45%, #0000 60%, #0007), var(--f); }
    .mk-mats .t { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; }

    @media (max-width: 620px) {
      .mk-tray { display: grid; } .mk-tray button { padding: 7px 4px; flex-direction: column; align-items: center; gap: 2px; }
      .mk small { font-size: 13px; overflow: hidden; text-overflow: ellipsis; max-width: 100%; }
      .mk-mats { gap: 8px; } .mk-mats button { flex: 1 1 0; padding: 8px; } .mk-mats .t { flex-direction: column; gap: 2px; min-width: 0; }
      .mk-mats .r { gap: 3px; }
      .mk-edge .wrap { gap: 6px; } .mk-edge button { flex: 1 1 0; width: 0; padding: 4px; } .mk-edge button > span { flex-direction: column; gap: 1px; padding: 5px 7px; }
    }
    /* the demo's scene buttons make way for these */
    [aria-label="Demo scenes"] { display: none !important; }
    .mk-bar { position: fixed; z-index: 50; left: 50%; bottom: 12px; translate: -50%; display: flex; flex-wrap: wrap; justify-content: center; gap: 6px; padding: 7px; width: max-content; max-width: calc(100vw - 16px);
      border-radius: 22px; background: #d5d9e0; box-shadow: 0 6px 22px #0009; }
    .mk-bar button { border: 0; border-radius: 16px; padding: 7px 13px; background: #fff; color: #1b222b; }
    .mk-bar [aria-pressed=true] { background: #1b6673; color: #fff; }
  ` }));

  const el = (tag, className, html = "") => Object.assign(document.createElement(tag), { className, innerHTML: html });
  const text = (node, value) => node && node.textContent.trim() !== value && (node.textContent = value);

  function switcher() {
    document.querySelectorAll(".mk-sw").forEach(x => x.remove());
    const kind = { tray: "mk-tray", labels: "mk-edge", mats: "mk-mats" }[way];
    const box = el("div", `mk mk-sw ${kind}`);
    const row = way === "labels" ? box.appendChild(el("div", "wrap")) : box;
    box.style.setProperty("--n", count);
    box.style.setProperty("--at", at);
    DESKS.slice(0, count).forEach((d, i) => {
      const words = `<b>${d.name}</b><small>${status(d)}</small>`;
      const inner = way === "tray" ? words : way === "labels" ? `<span>${words}</span>`
        : `<span class="r">${d.rolls.map(([c]) => `<i style="--f:${c}"></i>`).join("")}</span><span class="t">${words}</span>`;
      const b = row.appendChild(el("button", "", inner));
      b.setAttribute("aria-pressed", i === at);
      b.onclick = () => go(i);
    });
    if (way === "labels") document.querySelector(".edge").after(box);
    else document.querySelector(".desk header").after(box);
  }

  // The desk that's shown. The page may redraw its own words, so they're put back now and then.
  function dress() {
    const d = DESKS[at], desk = document.querySelector(".desk");
    if (!desk) return;
    desk.querySelectorAll(".ams:not(.one) .bay").forEach((bay, i) => bay.querySelector(".roll")?.style.setProperty("--c", d.rolls[i][0]));
    desk.querySelectorAll(".ams:not(.one) .face > *").forEach((tag, i) => text(tag.querySelector("b"), d.rolls[i][1]));
    const ht = desk.querySelector(".ams.one");
    if (ht) ht.style.visibility = at ? "hidden" : "";
    const printing = d.pct != null;
    for (const part of desk.querySelectorAll(".tapew, .live3, .tubes, .tail")) part.style.visibility = printing && (at === 0 || part.matches(".tapew")) ? "" : "hidden";
    if (at) { text(desk.querySelector(".tape b"), d.print ?? ""); text(desk.querySelector(".tape .num"), d.left ?? ""); }
    desk.querySelector(".cal")?.style.setProperty("--p", (d.pct ?? 0) / 100);
    const lcd = desk.querySelector(".lcd");
    if (lcd) lcd.style.visibility = at ? "hidden" : "";
  }

  async function go(to) {
    if (to === at) return;
    const by = Math.sign(to - at), room = document.querySelector("#printer");
    at = to;
    switcher();
    const slide = (from, till, easing) => still() ? null : room.animate({ translate: [from, till] }, { duration: 230, easing, fill: "forwards" });
    const out = slide("0", `${-by * 110}vw`, "cubic-bezier(.5,0,.9,.6)");
    await out?.finished;
    dress();
    const back = slide(`${by * 110}vw`, "0", "cubic-bezier(.1,.5,.3,1)");
    await back?.finished;
    out?.cancel(); back?.cancel();
  }

  function bar() {
    document.querySelector(".mk-bar")?.remove();
    const box = document.body.appendChild(el("div", "mk mk-bar"));
    const add = (label, on, act) => { const b = box.appendChild(el("button", "", label)); b.setAttribute("aria-pressed", on); b.onclick = act; };
    const redo = () => { history.replaceState(null, "", `#${way}-${count}`); at = Math.min(at, count - 1); switcher(); dress(); bar(); };
    for (const [id, label] of Object.entries(WAYS)) add(label, way === id, () => { way = id; redo(); });
    for (const c of [2, 4]) add(`${c} printers`, count === c, () => { count = c; redo(); });
  }

  const wait = setInterval(() => {
    if (!document.querySelector(".desk .ams .bay") || !document.querySelector(".edge")) return;
    clearInterval(wait);
    switcher(); bar(); dress();
    setInterval(dress, 700);
  }, 100);
})();
