// A few tools, dealt onto the desk's free space once per visit. They stay put after that, except for one that's in the
// way of something new: that one moves.
import { isHex } from "../lib/color";
import { seeded } from "../lib/math";
import { shop } from "../store.svelte";
import { isNarrow } from "./lamp.svelte";
import { isClear, layOut, toolsFor, type Bit, type Box, type Surroundings } from "./layout";
import { TOOLS, type ToolName } from "./tools";

const DEFAULT_COLOR = "#37b7c0";
/** Away this long, and it's a new visit. */
const NEW_VISIT = 30 * 60_000;
/** Everything on the desk that's there to be read or used. */
const IN_USE = "#mark,.sum,.hb,.desktray,.ams,.lite,.note,.gauge,.live3,#treat";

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
  #dealt = false;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #hiddenSince = 0;
  #cleanUp: () => void;

  constructor(desk: HTMLElement) {
    this.#desk = desk;
    this.#newVisit();
    const resized = new ResizeObserver(() => this.#dealt && this.#dealSoon(180));
    resized.observe(desk);
    // A print that starts, another tab's buttons, another printer
    const changed = new MutationObserver(() => this.#dealt && this.#dealSoon(180));
    changed.observe(desk.querySelector(".wrap")!, { childList: true, subtree: true });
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
      changed.disconnect();
      clearTimeout(this.#timer);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }

  destroy = () => this.#cleanUp();

  /** Deals for the first time, once the page has its final layout, so nothing lands where a label is about to be. */
  settle() {
    document.fonts.ready.then(() => this.#dealt || this.#dealSoon(250));
  }

  /** Deals what suits this size of desk, or moves what has come to be in the way. */
  deal() {
    const { clientWidth } = this.#desk;
    if (this.busy || !clientWidth) return;
    // Another printer's things are still sliding in
    if (document.documentElement.dataset.moving !== undefined) return this.#dealSoon(180);
    if (!this.#dealt) this.color = this.#loadedColor();
    this.#dealt = true;
    const size = `${Math.round(clientWidth)} ${document.documentElement.dataset.pose ?? ""}`;
    const around = this.#surroundings();
    const order = this.#order.filter(tool => !this.#gone.has(tool));
    const known = this.#layouts.get(size)?.filter(bit => !this.#gone.has(bit.tool));
    const clear = known?.filter(bit => isClear(bit, around.blocked)) ?? [];
    const layout =
      known && clear.length === known.length
        ? known
        : layOut(order, around, this.#seed, known?.length ?? toolsFor(around) - this.#gone.size, clear);
    this.#layouts.set(size, layout);
    if (layout.length !== this.bits.length || layout.some((bit, i) => bit !== this.bits[i])) this.bits = layout;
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
    this.#dealt = false;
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

  #surroundings(): Surroundings {
    const area = this.#desk.getBoundingClientRect();
    const { width, height } = area;
    const narrow = isNarrow(width);
    const margin = narrow ? 8 : 16;
    const around = ({ left, top, right, bottom }: Box): Box => ({
      left: left - area.left - margin,
      top: top - area.top - margin,
      right: right - area.left + margin,
      bottom: bottom - area.top + margin,
    });
    const boxes = (selector: string) =>
      [...this.#desk.querySelectorAll(selector)].map(el => el.getBoundingClientRect()).filter(box => box.width > 0);

    const blocked = [...boxes(IN_USE), ...this.#tubes()].map(around);
    const lamp = this.#desk.querySelector(".lamp")!.getBoundingClientRect().top - area.top;
    blocked.push({ left: 0, top: 0, right: width, bottom: lamp + (narrow ? 48 : 62) });
    const [gauge] = boxes(".gauge");
    if (gauge) blocked.push(around(roomForPrint(gauge, !!shop.data?.printer.job)));
    return { width, height, narrow, blocked };
  }

  /** The tubes, as a row of small boxes: they're long and bent, so one box would take up half the desk. */
  #tubes(): Box[] {
    return [...this.#desk.querySelectorAll<SVGPathElement>(".tubes .rim")].flatMap(path => {
      const matrix = path.getScreenCTM();
      const length = path.getTotalLength();
      if (!matrix) return [];
      return Array.from({ length: Math.ceil(length / 20) + 1 }, (_, i) => {
        const { x, y } = path.getPointAtLength(Math.min(length, i * 20)).matrixTransform(matrix);
        return { left: x - 5, top: y - 5, right: x + 5, bottom: y + 5 };
      });
    });
  }
}

/** Where the print's label and the live 3D print go. Their spot stays free, so nothing has to move when one starts. */
function roomForPrint({ left, top, right, bottom }: Box, printing: boolean): Box {
  const wide = right - left >= 440;
  return { left, top: top - (wide ? 60 : 22), right: right + (wide ? 26 : 14), bottom: bottom + (printing ? 0 : 90) };
}
