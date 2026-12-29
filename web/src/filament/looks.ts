// How each filament looks: what the owner saved for it, over what printshop ships, over the colors it was given. See
// specs/014-filament-looks/data-model.md.
import type { CatalogColor, Look, SavedLook, ServerState, Spool, Usage } from "../types";
import { finishOf, hasFiber, hasGlitter, hasSpecks } from "./paint";
import { GLITTER, SPECKS } from "./shipped";

/** What a filament is known by, as library.kind_of has it on the server. */
export function kindOf({ brand, line, color, hex }: Pick<Spool, "brand" | "line" | "color" | "hex">) {
  return `${brand.trim()}|${line.trim()}|${color.trim() || hex.join(",")}`.toLowerCase();
}

interface Filament extends Look {
  brand?: string;
  color?: string;
}

const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
/** Orders and printer slots may not say who made it. */
const isBambus = ({ brand }: Filament) => !brand || /^bambu/i.test(brand.trim());

/** Bambu's listed color for a filament, found by its name, or by its colors when it has none. */
export function listed(filament: Filament, catalog: CatalogColor[]) {
  const { line, color, hex } = filament;
  if (!isBambus(filament)) return undefined;
  return catalog.find(
    c => same(c.line, line) && (color ? same(c.name, color) : c.hex.join().toUpperCase() === hex.join().toUpperCase()),
  );
}

/** `saved` is what the owner set for it, if anything. */
export function lookOf(filament: Filament, saved: SavedLook | undefined, catalog: CatalogColor[]) {
  const name = `${filament.line}|${filament.color ?? ""}`.toLowerCase();
  return {
    hex: filament.hex,
    clear: !!filament.clear,
    split: !!listed(filament, catalog)?.code?.startsWith("T"),
    glitter: (isBambus(filament) && GLITTER[name]) || [],
    // A marble printshop doesn't know starts with dark ones
    specks: (isBambus(filament) && SPECKS[name]) || (hasSpecks(filament.line) ? ["#4B4B4D"] : []),
    ...saved,
  };
}

/** How one of Bambu's listed colors looks on the shelf, with what the owner saved for it. */
export function catalogLook(
  color: CatalogColor,
  saved: Record<string, SavedLook> | undefined,
  catalog: CatalogColor[],
) {
  const filament = { ...color, brand: "Bambu Lab", color: color.name };
  return { ...lookOf(filament, saved?.[kindOf(filament)], catalog), line: color.line };
}

/** The state with every spool and slot looking as its filament does. A spool's own colors stay in `given`. */
export function dress(sent: ServerState, catalog: CatalogColor[]): ServerState {
  const spools = sent.spools.map(s => ({
    ...s,
    ...lookOf(s, s.look, catalog),
    given: { hex: s.hex, clear: !!s.clear },
  }));
  const byId = new Map(spools.map(s => [s.id, s]));
  const printers = sent.printers.map(desk => ({
    ...desk,
    printer: {
      ...desk.printer,
      units: desk.printer.units?.map(unit => ({
        ...unit,
        slots: unit.slots.map(slot => {
          if (!slot.loaded) return slot;
          const spool = slot.spool ? byId.get(slot.spool) : undefined;
          if (!spool) return { ...slot, ...lookOf(slot, undefined, catalog) };
          const { hex, clear, split, glitter, specks, finish, shimmer, fiber } = spool;
          return { ...slot, hex, clear, split, glitter, specks, finish, shimmer, fiber };
        }),
      })),
    },
  }));
  return { ...sent, spools, printers };
}

/** A print's filament takes the look of its spool, or of another of the same filament. */
export function dressUsage(usage: Usage, spools: Spool[]): Usage {
  return {
    ...usage,
    lines: usage.lines.map(line => {
      const spool =
        spools.find(s => s.id === line.spool) ??
        spools.find(s => !!line.color && same(s.line, line.line) && same(s.color, line.color));
      return spool ? { ...line, hex: spool.hex, split: spool.split } : line;
    }),
  };
}

/** What can be changed about a filament on its card. Bambu's only have what the product has. */
export function offers(filament: Filament & { brand: string }, catalog: CatalogColor[]) {
  const bambu = /^bambu/i.test(filament.brand.trim());
  const strict = bambu && catalog.some(c => same(c.line, filament.line));
  const known = bambu ? listed(filament, catalog) : undefined;
  return {
    /** Adding and removing colors. One left with another number than Bambu's can be put right by hand. */
    count: !known || known.hex.length !== filament.hex.length,
    blend: !known,
    finish: !strict,
    glitter: !strict || hasGlitter(filament.line),
    specks: !strict || hasSpecks(filament.line),
    /** See-through and fiber flecks. */
    extras: !strict,
  };
}
export type Offers = ReturnType<typeof offers>;

/** The spools of the same filament, going by the colors they were given. */
export const alike = (spools: Spool[], filament: Pick<Spool, "brand" | "line" | "color" | "hex">) =>
  spools.filter(s => kindOf({ ...s, hex: s.given?.hex ?? s.hex }) === kindOf(filament));

/** What's saved from a card: only what could be changed on it, so another material's options don't come along. */
export function lookToSave(look: SavedLook & { hex: string[] }, offer: Offers, line: string): SavedLook {
  const finish = look.finish ?? finishOf(line);
  return {
    hex: look.hex,
    split: !!look.split,
    ...(offer.glitter && { glitter: look.glitter ?? [] }),
    ...(offer.specks && { specks: look.specks ?? [] }),
    ...(offer.finish && { finish }),
    ...(finish === "metallic" && { shimmer: look.shimmer ?? "#FFFFFF" }),
    ...(offer.extras && { clear: !!look.clear, fiber: look.fiber ?? hasFiber(line) }),
  };
}

/** The parts of a drawn filament that make up its look. */
export function lookFrom({ hex, split, finish, glitter, specks, shimmer, clear, fiber }: Partial<Look>) {
  return { hex: hex ?? [], split, finish, glitter, specks, shimmer, clear, fiber };
}
