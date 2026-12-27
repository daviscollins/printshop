// A mockup, not the feature: the fine print on a project that won a filament chicken, and a spool's history on its card.
(() => {
  document.head.append(Object.assign(document.createElement("style"), { textContent: `
    .dw .card { position: relative; }
    .dw .card .fine { position: absolute; right: 13px; top: 50%; translate: 0 -50%; text-align: right; font: 600 9.5px/1.45 var(--din); letter-spacing: .07em;
      text-transform: uppercase; color: #1f273180; }
    .past { padding: 0 24px; margin: 14px 0 4px; }
    .past h3 { margin: 0; font: 700 16px/1.2 var(--din); } .past p { margin: 2px 0 10px; font-size: 13.5px; color: var(--ink2); }
    .past .rod { width: 100%; height: 14px; border-radius: 7px; margin-bottom: 12px; }
    .past ul { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: minmax(0, 1fr) max-content max-content; gap: 5px 18px; font-size: 14px; }
    .past li { display: contents; } .past li > :last-child { text-align: right; font-variant-numeric: tabular-nums; } .past li > :nth-child(2), .past .rest > * { color: var(--ink2); }
  ` }));
  const PRINTS = [["ripple lamp", "Dec 7", 180], ["ripple lamp", "Oct 17", 260], ["plant pots", "Oct 4", 140], ["cookie cutters", "Sep 21", 95], ["No project", "Sep 9", 115]];
  const LEFT = 12, LOST = 1000 - LEFT - PRINTS.reduce((n, p) => n + p[2], 0);
  setInterval(() => {
    [...document.querySelectorAll("button")].find(b => b.textContent.trim() === "Look around")?.click();
    for (const card of document.querySelectorAll('.dw[data-p="ripple lamp"] .card'))
      if (!card.querySelector(".fine")) card.insertAdjacentHTML("beforeend", '<span class="fine">Contains<br>magic filament</span>');
    const quick = document.querySelector(".quick");
    if (!quick || document.querySelector(".past")) return;
    const f = getComputedStyle(document.querySelector("#pv .spool i")).getPropertyValue("--c").match(/#\w{6}/)[0];
    const part = (g, c) => `<i style="--g:${g};--f:${c}"></i>`;
    quick.insertAdjacentHTML("beforebegin", `<section class="past"><h3>What became of it</h3>
      <p>Opened Sep 8, finished Dec 27. It lasted 110 days and won 1 filament chicken.</p>
      <span class="rod">${PRINTS.map(p => part(p[2], f)).join("")}${part(LOST, "#a3aab4")}${part(LEFT, "#e8ebef")}</span>
      <ul>${PRINTS.map(([n, d, g]) => `<li><span>${n}</span><span>${d}</span><span>${g} g</span></li>`).join("")}
      <li class="rest"><span>Not recorded</span><span></span><span>${LOST} g</span></li><li class="rest"><span>Left on the spool</span><span></span><span>${LEFT} g</span></li></ul></section>`);
  }, 300);
})();
