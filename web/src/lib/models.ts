// What the page shows differently for each printer model. app/printshop/models.py describes the rest, under the
// same ids.
import type { ModelId } from "../types";

export interface Model {
  id: ModelId;
  name: string;
  /** Whether setup lets it be picked yet. */
  offered: boolean;
  /** Where to find what connecting needs, on this printer and its screen. */
  help?: { ip: string; serial: string; code: string };
}

/** The AMS units either printer takes. app/printshop/models.py has the same. */
export const AMS_UNITS = ["AMS 2 Pro", "AMS", "AMS HT"];

export const MODELS: Model[] = [
  {
    id: "P2S",
    name: "P2S",
    offered: true,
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
    // From third-party guides, not from Bambu: see research.md in specs/001-p1s-support
    help: {
      ip: "On the printer's screen, open Settings, then WLAN. It's the IP line.",
      serial:
        "On the QR code sticker inside the printer, upper right. Also on the box, and in Bambu Handy under the printer's details.",
      code: "On the same WLAN screen. It changes if you refresh it there.",
    },
  },
];

/** Nothing for no model: one printer's details are never shown for another. */
export const modelOf = (id: string | undefined) => MODELS.find(m => m.id === id);
