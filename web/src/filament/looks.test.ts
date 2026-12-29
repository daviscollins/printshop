import { describe, expect, it } from "vitest";
import type { CatalogColor, ServerState, Spool } from "../types";
import { catalogLook, dress, kindOf, lookOf, offers } from "./looks";

const catalog = [
  { line: "PLA Silk", name: "Blue Hawaii", code: "T4", sku: "1", hex: ["#418FDE", "#70C884"] },
  { line: "PLA Silk", name: "Dawn Radiance", code: "M8", sku: "2", hex: ["#EC984C", "#6CD4BC"] },
  { line: "PLA Galaxy", name: "Nebulae", code: "M1", sku: "3", hex: ["#424379"] },
  { line: "PLA Marble", name: "White Marble", code: "D4", sku: "4", hex: ["#F7F3F0"] },
] as CatalogColor[];

const spool = (color: string, line: string, fields: Partial<Spool> = {}) =>
  ({
    id: color,
    brand: "Bambu Lab",
    line,
    color,
    hex: catalog.find(c => c.name === color)?.hex ?? [],
    ...fields,
  }) as Spool;

describe("kindOf", () => {
  it("is the brand, material and color name", () => {
    const filament = { brand: " Bambu Lab ", line: "PLA Silk", color: "Dawn Radiance", hex: [] };
    expect(kindOf(filament)).toBe("bambu lab|pla silk|dawn radiance");
  });
  it("goes by the colors without a name", () => {
    expect(kindOf({ brand: "", line: "PLA", color: "", hex: ["#AA0000", "#00BB00"] })).toBe("|pla|#aa0000,#00bb00");
  });
});

describe("lookOf", () => {
  it("knows which of Bambu's filaments are side by side", () => {
    expect(lookOf(spool("Blue Hawaii", "PLA Silk"), undefined, catalog).split).toBe(true);
    expect(lookOf(spool("Dawn Radiance", "PLA Silk"), undefined, catalog).split).toBe(false);
  });
  it("doesn't take another brand's filament for Bambu's", () => {
    expect(lookOf(spool("Blue Hawaii", "PLA Silk", { brand: "eSUN" }), undefined, catalog).split).toBe(false);
  });
  it("has the shipped glitter and specks", () => {
    expect(lookOf(spool("Nebulae", "PLA Galaxy"), undefined, catalog).glitter).toEqual(["#4FD6B0", "#7BE07A"]);
    expect(lookOf(spool("White Marble", "PLA Marble"), undefined, catalog).specks).toHaveLength(2);
  });
  it("puts what was saved over what's shipped", () => {
    const look = lookOf(spool("Blue Hawaii", "PLA Silk"), { split: false, hex: ["#000000"] }, catalog);
    expect([look.split, look.hex]).toEqual([false, ["#000000"]]);
  });
});

describe("dress", () => {
  const state = (spools: Spool[]) => ({ spools, printers: [] }) as unknown as ServerState;

  it("keeps the colors a spool was given", () => {
    const sent = state([spool("Dawn Radiance", "PLA Silk", { look: { hex: ["#111111"] } })]);
    const [shown] = dress(sent, catalog).spools;
    expect(shown.hex).toEqual(["#111111"]);
    expect(shown.given).toEqual({ hex: ["#EC984C", "#6CD4BC"], clear: false });
  });
  it("gives a slot the look of the spool that's in it", () => {
    const sent = state([spool("Blue Hawaii", "PLA Silk")]);
    const slot = { loaded: true, spool: "Blue Hawaii", line: "PLA Silk", hex: ["#418FDE"] };
    sent.printers = [{ printer: { units: [{ slots: [slot] }] } }] as unknown as ServerState["printers"];
    const shown = dress(sent, catalog).printers[0].printer.units![0].slots[0];
    expect(shown).toMatchObject({ split: true, hex: ["#418FDE", "#70C884"] });
  });
});

describe("offers", () => {
  const of = (color: string, line: string, brand = "Bambu Lab") => offers(spool(color, line, { brand }), catalog);

  it("keeps a listed Bambu filament to what the product has", () => {
    const galaxy = { count: false, blend: false, finish: false, glitter: true, specks: false, extras: false };
    expect(of("Nebulae", "PLA Galaxy")).toEqual(galaxy);
    expect(of("White Marble", "PLA Marble")).toMatchObject({ glitter: false, specks: true });
  });
  it("frees the colors of one that isn't listed, but not its finish", () => {
    expect(offers(spool("New", "PLA Silk", { hex: ["#111111"] }), catalog)).toMatchObject({
      count: true,
      blend: true,
      finish: false,
    });
  });
  it("offers everything for other brands and materials Bambu doesn't list", () => {
    const all = { count: true, blend: true, finish: true, glitter: true, specks: true, extras: true };
    expect(of("Blue Hawaii", "PLA Silk", "eSUN")).toEqual(all);
    expect(of("Anything", "PLA Nothing")).toEqual(all);
  });
});

describe("catalogLook", () => {
  it("has what was saved for that listed color, over Bambu's", () => {
    const saved = { "bambu lab|pla silk|dawn radiance": { hex: ["#000000", "#FFFFFF"] } };
    expect(catalogLook(catalog[1], saved, catalog)).toMatchObject({ hex: ["#000000", "#FFFFFF"], line: "PLA Silk" });
    expect(catalogLook(catalog[0], saved, catalog)).toMatchObject({ hex: catalog[0].hex, split: true });
  });
});
