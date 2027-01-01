<script lang="ts">
  // The mock layouts: rows of equal slots that run the whole width of the wall
  import { kilograms, plural } from "../lib/format";
  import type { Spool } from "../types";
  import Item from "./Item.svelte";
  import { hueOf, type Stock } from "./spools";

  interface Group { name: string; spools: Spool[]; left: number }
  interface Props { shelves: Group[]; sort: string; stock: Stock; need: number; edge: number; }
  let { shelves, sort, stock, need, edge }: Props = $props();
  /** Part of a group that stands on one row. Widths count half slots. */
  interface Run { name: string; meta: string; spools: Spool[]; at: number; span: number; half: boolean; first: boolean }

  /** Which of the three ways the wall is arranged: whole shelves that fit, whole shelves A to Z, or one long shelf. */
  const mode = $derived(sort === "fit" || sort === "material" ? sort : "long");
  let width = $state(1192);
  const cols = $derived(Math.max(3, Math.floor(width / 124)));
  const boxed = (s: Spool) => (s.state === "sealed" || s.state === "ordered") && !s.loaded;
  const sum = (l: Spool[]) => l.reduce((n, s) => n + s.left, 0);
  const metaOf = (l: Spool[]) => `${plural(l.length, "spool")}, ${kilograms(sum(l))}`;

  /** Groups one after another, going on in the next row where one is full. */
  function runOn(groups: (Group & { half?: boolean })[]): Run[][] {
    const rows: Run[][] = [[]];
    let at = 0;
    for (const g of groups) {
      const w = g.half ? 1 : 2;
      let rest = g.spools, first = true;
      while (rest.length) {
        let room = Math.floor((cols * 2 - at) / w);
        if (!room) { rows.push([]); at = 0; room = (cols * 2) / w; }
        const here = rest.slice(0, room);
        rows.at(-1)!.push({ name: g.name, meta: g.spools.length > 1 ? metaOf(g.spools) : "", spools: here, at, span: here.length * w, half: !!g.half, first });
        at += here.length * w;
        rest = rest.slice(room);
        first = false;
      }
    }
    return rows;
  }

  /** Whole groups, in the order that fills the rows best. The first one left always goes next. */
  function bestFit(groups: Group[]): Run[][] {
    const rows: Run[][] = [];
    let left = [...groups];
    const run = (g: Group, spools: Spool[], at: number, first: boolean): Run =>
      ({ name: g.name, meta: metaOf(g.spools), spools, at, span: spools.length * 2, half: false, first });
    while (left.length) {
      const g = left.shift()!;
      let rest = g.spools, first = true;
      while (rest.length > cols) { rows.push([run(g, rest.slice(0, cols), 0, first)]); rest = rest.slice(cols); first = false; }
      const row = [run(g, rest, 0, first)];
      let room = cols - rest.length;
      let best: Group[][] = [[]];
      for (const o of left) for (let n = room - o.spools.length; n >= 0; n--)
        if (best[n] && !best[n + o.spools.length]) best[n + o.spools.length] = [...best[n], o];
      const pick = best.findLast(Boolean) ?? [];
      let at = rest.length * 2;
      for (const o of pick) { row.push(run(o, o.spools, at, true)); at += o.spools.length * 2; }
      left = left.filter(o => !pick.includes(o));
      rows.push(row);
    }
    return rows;
  }

  /** Whole groups from A to Z, each on the next row if this one hasn't room for it. */
  function inOrder(groups: Group[]): Run[][] {
    const rows: Run[][] = [];
    let at = cols * 2;
    for (const g of groups)
      for (let rest = g.spools, first = true; rest.length; first = false) {
        const here = rest.slice(0, cols);
        if (at + here.length * 2 > cols * 2) { rows.push([]); at = 0; }
        rows.at(-1)!.push({ name: g.name, meta: metaOf(g.spools), spools: here, at, span: here.length * 2, half: false, first });
        at += here.length * 2;
        rest = rest.slice(cols);
      }
    return rows;
  }

  const rows = $derived.by(() => {
    if (mode === "material") return inOrder(shelves);
    if (mode === "fit") {
      const [best, plain] = [bestFit(shelves), inOrder(shelves)];
      return best.length <= plain.length ? best : plain;
    }
    const all = shelves.flatMap(s => s.spools);
    const by = (s: Spool) => (sort === "left" ? s.left : sort === "dried" ? +(s.dried || "0").replace(/\D/g, "") : hueOf(s.hex[0]));
    return runOn([{ name: "", spools: all.toSorted((a, b) => by(a) - by(b)), left: 0 }]);
  });
</script>

<div class={["m-bay", mode === "long" ? "m-v3" : "m-v1"]} bind:clientWidth={width} style:--cols={cols}>
  {#each rows as row, i (i)}
    <div class="m-line">
      {#if mode === "long"}<span class="m-plank"></span>{/if}
      {#each row as r, j (r.name + r.first)}
        <section class="m-run" style:grid-column="{r.at + 1} / span {r.span}" style:--n={r.spools.length}>
          {#if mode !== "long"}
            <h2 class="etch">{#if r.first}{r.name}<span class="num">{r.meta}</span>{/if}</h2>
            <span class={["m-plank", { "m-l": j === 0, "m-r": r.at + r.span === cols * 2 }]}></span>
          {/if}
          {#each r.spools as s (s.id)}<Item {s} {stock} {need} {edge} caption={mode === "long" ? "material" : "full"} />{/each}
        </section>
      {/each}
    </div>
  {/each}
</div>
