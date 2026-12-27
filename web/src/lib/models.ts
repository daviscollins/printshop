// What the page shows differently for each printer model. app/printshop/models.py describes the rest, under the
// same ids.
import type { ModelId } from "../types";

export interface Hotends {
  /** What each size is sold in. */
  materials: Record<string, string[]>;
  /** The sizes that also come as high flow. */
  highFlow: string[];
  /** What to know about them, when picking one. */
  note: string;
}

/** What was saved before there was more than one model is about this one. */
export const FIRST: ModelId = "P2S";

export interface Model {
  id: ModelId;
  name: string;
  /** Whether setup lets it be picked yet. */
  offered: boolean;
  /** Setup marks it "Beta". */
  beta: boolean;
  /** Where to find what connecting needs, on this printer and its screen. */
  help?: { ip: string; serial: string; code: string };
  /** Which drawing of it PrinterArt.svelte has. */
  art: "p2s" | "p1s" | "a1";
  /** The AMS units it takes, in the order setup offers them. */
  ams: string[];
  /** Whether an AMS can stand on top of it. */
  amsOnTop: boolean;
  /** What else some of its AMS units need, said when setting up. */
  amsNote?: string;
  hotends: Hotends;
  // The rest is what the demo plays out, and app/printshop/models.py decides for real
  serial: string;
  chamber: boolean;
  stockNozzle: string;
  /** The other things in its box. */
  spares: string[];
}

/** The AMS units with a box around the spools. */
const BOXED = ["AMS 2 Pro", "AMS", "AMS HT"];

export const MODELS: Model[] = [
  {
    id: "P2S",
    name: "P2S",
    offered: true,
    beta: false,
    art: "p2s",
    ams: ["AMS 2 Pro", "AMS", "AMS HT"],
    amsOnTop: true,
    hotends: {
      materials: {
        "0.2": ["Stainless steel"],
        "0.4": ["Hardened steel", "Tungsten carbide"],
        "0.6": ["Hardened steel", "Tungsten carbide"],
        "0.8": ["Hardened steel", "Tungsten carbide"],
      },
      highFlow: ["0.4", "0.6", "0.8"],
      note: "On the P2S the nozzle and hotend are one piece.",
    },
    serial: "22E",
    chamber: true,
    stockNozzle: "Hardened steel",
    spares: ["Silicone sock", "Filament cutter", "Nozzle wiping pad", "Lubricant oil", "Lubricant grease"],
    help: {
      ip: "On the printer's screen, on the LAN Only page of the settings. Leave LAN Only itself off.",
      serial: "Under Device Information, and on the printer's label.",
      code: "On the same LAN Only page. It changes if you refresh it there.",
    },
  },
  {
    id: "P1S",
    name: "P1S",
    offered: true,
    beta: true,
    art: "p1s",
    ams: ["AMS 2 Pro", "AMS", "AMS HT"],
    amsOnTop: true,
    // It takes its own hotends: no high flow, no tungsten carbide, and 0.4 mm stainless comes in the box
    hotends: {
      materials: {
        "0.2": ["Stainless steel"],
        "0.4": ["Stainless steel", "Hardened steel"],
        "0.6": ["Hardened steel"],
        "0.8": ["Hardened steel"],
      },
      highFlow: [],
      note: "",
    },
    serial: "01P",
    chamber: false,
    stockNozzle: "Stainless steel",
    spares: ["Unclogging pin"],
    // From third-party guides, not from Bambu: see research.md in specs/001-p1s-support
    help: {
      ip: "On the printer's screen, open Settings, then WLAN. It's the IP line.",
      serial:
        "On the QR code sticker inside the printer, upper right. Also on the box, and in Bambu Handy under the printer's details.",
      code: "On the same WLAN screen. It changes if you refresh it there.",
    },
  },
  {
    id: "A1",
    name: "A1",
    offered: true,
    beta: true,
    art: "a1",
    // From searches, not from Bambu's own pages, and not tried on a real A1: see research.md in specs/002-a1-support
    help: {
      ip: "On the printer's screen, open Settings, then LAN Only Mode (on page 3). Try connecting with it off. Turn it on only if that fails: Bambu Handy then can't watch the printer from away.",
      serial: "Under Settings, then Device.",
      code: "On the same LAN Only page. It changes if you refresh it there.",
    },
    ams: ["AMS lite", "AMS 2 Pro", "AMS", "AMS HT"],
    amsOnTop: false,
    amsNote: "An AMS 2 Pro, AMS or AMS HT connects through Bambu's A1 AMS Hub, which is sold separately.",
    // Its own hotends: no high flow, no tungsten carbide, and 0.4 mm stainless comes in the box
    hotends: {
      materials: {
        "0.2": ["Stainless steel"],
        "0.4": ["Stainless steel", "Hardened steel"],
        "0.6": ["Hardened steel"],
        "0.8": ["Hardened steel"],
      },
      highFlow: [],
      note: "",
    },
    serial: "039",
    chamber: false,
    stockNozzle: "Stainless steel",
    spares: ["Purge wiper", "PTFE tube"],
  },
];

/** The AMS units setup offers for a model. Before one is picked, the boxed ones. */
export const amsOf = (id: string | undefined) => modelOf(id)?.ams ?? BOXED;

/** What stays picked in setup: nothing, if the printer can't take it. */
export const keptAms = (ams: string, model: string | undefined) => (amsOf(model).includes(ams) ? ams : "");

/** Setup marks every AMS but this one "Beta", as it does the printers above that aren't the P2S. */
export const isBetaAms = (ams: string) => ams !== "AMS 2 Pro";

/** Every AMS some model takes. */
export const ALL_AMS = [...new Set(MODELS.flatMap(m => m.ams))];

/** Nothing for no model: one printer's details are never shown for another. */
export const modelOf = (id: string | undefined) => MODELS.find(m => m.id === id);
