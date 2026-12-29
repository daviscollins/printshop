// A few tools, dealt onto the desk's free space once per visit. They stay put after that, whatever else changes.
import { isHex } from "../lib/color";
import { seeded } from "../lib/math";
import { shop } from "../store.svelte";
import { isNarrow } from "./lamp.svelte";
import { layOut, type Bit, type Box } from "./layout";
import { TOOLS, type ToolName } from "./tools";

const DEFAULT_COLOR = "#37b7c0";
/** Away this long, and it's a new visit. */
const NEW_VISIT = 30 * 60_000;

export class Clutter {
  bits = $state.raw<Bit[]>([]);
  color = $state(DEFAULT_COLOR);
  /** A cat is using the desk, so nothing gets dealt. */
  busy = false;

  #desk: HTMLElement;
  #seed = 0;
  #order: ToolName[] = [];
  #gone = new Set<ToolName>();
  /** What lies where, for each size the desk has had. */
  #layouts = new Map<string, Bit[]>();
  #dealt = "";
  #timer: ReturnType<typeof setTimeout> | undefined;
  #hiddenSince = 0;
  #cleanUp: () => void;

  constructor(desk: HTMLElement) {
    this.#desk = desk;
    this.#newVisit();
    const resized = new ResizeObserver(() => this.#dealt && this.#dealSoon(180));
    resized.observe(desk);
    const onVisibility = () => {
      if (document.hidden) this.#hiddenSince = Date.now();
      else if (this.#dealt && !this.busy && Date.now() - this.#hiddenSince > NEW_VISIT) {
        this.#newVisit();
        this.deal();
      }
    };
    document.addEventListener("visibilitychange", onVisibility);
    this.#cleanUp = () => {
      resized.disconnect();
      clearTimeout(this.#timer);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }

  destroy = () => this.#cleanUp();

  /** Deals for the first time, once the page has its final layout, so nothing lands where a label is about to be. */
  settle() {
    document.fonts.ready.then(() => this.#dealt || this.#dealSoon(250));
  }

  deal() {
    const { clientWidth } = this.#desk;
    const size = `${Math.round(clientWidth)} ${document.documentElement.dataset.pose ?? ""}`;
    if (this.busy || !clientWidth || this.#dealt === size) return;
    if (!this.#dealt) this.color = this.#loadedColor();
    this.#dealt = size;
    let layout = this.#layouts.get(size);
    if (!layout) {
      layout = layOut(this.#order, this.#surroundings(), this.#seed);
      this.#layouts.set(size, layout);
    }
    this.bits = layout.filter(bit => !this.#gone.has(bit.tool));
  }

  /** It was knocked off the desk. */
  lose(bit: Bit) {
    this.#gone.add(bit.tool);
    this.bits = this.bits.filter(b => b !== bit);
  }

  #newVisit() {
    this.#seed = Math.floor(Math.random() * 2 ** 31);
    const random = seeded(this.#seed);
    const places = new Map((Object.keys(TOOLS) as ToolName[]).map(tool => [tool, random()]));
    this.#order = [...places.keys()].sort((a, b) => places.get(a)! - places.get(b)!);
    this.#gone.clear();
    this.#layouts.clear();
    this.#dealt = "";
  }

  #dealSoon(ms: number) {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => this.deal(), ms);
  }

  #loadedColor() {
    const slots = (shop.data?.printer.units ?? []).flatMap(u => u.slots);
    const colors = slots
      .flatMap(s => (s.loaded && s.hex.length ? [s.hex[0].slice(0, 7)] : []))
      .filter(hex => isHex(hex) && hex !== "#000000");
    return colors.length ? colors[this.#seed % colors.length] : DEFAULT_COLOR;
  }

  #surroundings() {
    const area = this.#desk.getBoundingClientRect();
    const { width, height } = area;
    const narrow = isNarrow(width);
    const boxes = (selector: string, margin = 0): Box[] =>
      [...this.#desk.querySelectorAll(selector)]
        .map(el => el.getBoundingClientRect())
        .filter(box => box.width > 0)
        .map(box => ({
          left: box.left - area.left - margin,
          top: box.top - area.top - margin,
          right: box.right - area.left + margin,
          bottom: box.bottom - area.top + margin,
        }));

    const blocked = boxes("#mark,.sum,.hb,.desktray,.tape,.note,.live3,#treat", 8);
    blocked.push({ left: 0, top: 0, right: width, bottom: boxes(".lamp")[0].top + (narrow ? 48 : 62) });
    const [gauge] = boxes(".gauge");
    if (gauge && shop.data?.printer.job) blocked.push(roomForPrint(gauge, width));
    // An AMS lite has no box for a tool to slip under: it would show between the spools
    blocked.push(...boxes(".lite", 8));
    return { width, height, narrow, blocked, covering: boxes(".ams,.cal") };
  }
}

/** Where the live 3D print stands. It shows up later, so keep its spot free. */
function roomForPrint(gauge: Box, deskWidth: number): Box {
  const width = gauge.right - gauge.left;
  if (width < 301) return gauge; // the stylesheet stacks it there
  const compact = width < 440;
  return {
    left: gauge.right - (compact ? 175 : 270),
    top: gauge.top - 60,
    right: deskWidth,
    bottom: gauge.top + (compact ? 90 : 120),
  };
}
