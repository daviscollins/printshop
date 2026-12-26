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
    offered: false,
  },
];

/** Nothing for no model: one printer's details are never shown for another. */
export const modelOf = (id: string | undefined) => MODELS.find(m => m.id === id);
