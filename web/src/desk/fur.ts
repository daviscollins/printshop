// The cats' arms, painted hair by hair once and then reused.
// Hairs lie toward the paw, in clumps, and splay out at the edges.
import { clamp, seeded, smoothNoise } from "../lib/math";

export type Cat = "ari" | "wyatt";

interface Coat {
  seed: number;
  /** How long the hairs are, and how wide the arm is. */
  long: number;
  slim: number;
  hue: number;
  saturation: number;
  /** The darkest the coat gets, and how much lighter it is where the light hits. */
  tone: number;
  span: number;
  /** How dark the stripes are, and how far apart. */
  band: number;
  every: number;
  /** The paw from top to bottom, and the hue, saturation and tone of its hairs. */
  mitt: [string, string, string];
  paw: [number, number, number];
  /** The lines between the toes, and the skin under the coat. */
  line: string;
  under: string;
  wisps: number;
}

const COATS: Record<Cat, Coat> = {
  // A short gray tabby coat and a white mitt
  ari: {
    seed: 41,
    long: 0.42,
    slim: 0.9,
    hue: 30,
    saturation: 5,
    tone: 33,
    span: 30,
    band: 21,
    every: 9.5,
    mitt: ["#ffffff", "#f1efec", "#aca7a1"],
    paw: [34, 6, 66],
    line: "104,97,90",
    under: "#4a4642",
    wisps: 130,
  },
  // A long light orange one
  wyatt: {
    seed: 77,
    long: 1,
    slim: 1,
    hue: 29,
    saturation: 66,
    tone: 47,
    span: 35,
    band: 9,
    every: 11.5,
    mitt: ["#fff6e9", "#f8dfc0", "#c89b72"],
    paw: [30, 62, 62],
    line: "122,74,38",
    under: "#a9672f",
    wisps: 420,
  },
};

/** The painting, in its own pixels per unit. The middle of the paw is at `originX`, halfway down. */
export const FUR = { width: 700, height: 160, originX: 60, density: 2 };
const HAIRS = { mitt: 1500, arm: 7600 };

const MITT =
  "M40-22C16-27-8-29-24-26-36-30-48-23-45-14-55-14-60-4-54 1-60 7-54 16-45 15-47 24-36 30-24 26-8 29 16 27 40 22z";
const TOES = [
  [-46, -14.5, -27, -11],
  [-55, 1, -31, 0.5],
  [-46, 15, -27, 11.5],
];

const painted: Partial<Record<Cat, HTMLCanvasElement>> = {};
export const furOf = (cat: Cat) => (painted[cat] ??= paint(COATS[cat]));

function paint(coat: Coat) {
  const canvas = document.createElement("canvas");
  const { width, height, originX, density } = FUR;
  canvas.width = width * density;
  canvas.height = height * density;
  const g = canvas.getContext("2d")!;
  const random = seeded(coat.seed);
  g.scale(density, density);
  g.translate(originX, height / 2);

  const spots = Array.from({ length: 4096 }, random);
  const clumps = smoothNoise((column, row) => spots[(column * 57 + row * 131) & 4095]);
  const halfWidth = (x: number) => (23 + clamp(x * 0.05, 0, 16)) * coat.slim;
  /** Light comes from above. `v` runs from the top edge, -1, to the bottom one, 1. */
  const light = (v: number) => 1 - 0.5 * Math.max(0, v + 0.25) ** 1.5 - 0.1 * Math.max(0, -v - 0.8);

  /** One hair from its root, `length` toward the paw and `drop` down, thinner at the tip. */
  const hair = (x: number, y: number, length: number, drop: number, bend: number, thickness: number, color: string) => {
    const tipX = x - length;
    const tipY = y + drop;
    const middleX = x - length * 0.5;
    const middleY = y + drop * 0.3 + bend;
    g.fillStyle = color;
    g.beginPath();
    g.moveTo(x, y - thickness);
    g.quadraticCurveTo(middleX, middleY - thickness * 0.8, tipX, tipY);
    g.quadraticCurveTo(middleX, middleY + thickness * 0.8, x, y + thickness);
    g.fill();
  };

  paintMitt();
  paintArm();
  paintWisps();
  return canvas;

  function paintMitt() {
    const shape = new Path2D(MITT);
    const shade = g.createLinearGradient(0, -28, 0, 28);
    const [hue, saturation, tone] = coat.paw;
    coat.mitt.forEach((color, i) => shade.addColorStop(i / 2, color));
    g.fillStyle = shade;
    g.fill(shape);
    for (let i = 0; i < HAIRS.mitt; i++) {
      const x = -52 + (i / HAIRS.mitt) * 92;
      const v = random() * 2 - 1;
      const y = v * (x < -44 ? 14 : 26);
      if (!g.isPointInPath(shape, (x + originX) * density, (y + height / 2) * density)) continue;
      const lightness = Math.min(98, tone + 32 * light(v) + (random() - 0.5) * 9);
      const length = (7 + random() * 7) * (0.5 + coat.long * 0.5) * (x < -40 ? 0.55 : 1);
      hair(
        x + 3,
        y,
        length,
        v ** 3 * 4 + (random() - 0.5) * 2,
        0,
        0.7,
        `hsla(${hue + random() * 6},${saturation * (1 + random() * 0.3)}%,${lightness}%,.75)`,
      );
    }

    // The lines between the toes, each from a few faint strokes
    g.lineCap = "round";
    for (const [x1, y1, x2, y2] of TOES)
      for (let k = 0; k < 9; k++) {
        g.strokeStyle = `rgba(${coat.line},${0.13 + random() * 0.1})`;
        g.lineWidth = 1 + random() * 1.6;
        g.beginPath();
        g.moveTo(x1 + random() * 2, y1 + (random() - 0.5) * 1.4);
        g.quadraticCurveTo(
          (x1 + x2) / 2,
          (y1 + y2) / 2 + (random() - 0.5) * 2,
          x2 - random() * 8,
          y2 + (random() - 0.5) * 1.6,
        );
        g.stroke();
      }
  }

  /** Skin first, then the coat from the wrist to the shoulder, so every hair overlaps the ones ahead of it. */
  function paintArm() {
    const wrist = 44;
    const shoulder = 640;
    g.fillStyle = coat.under;
    g.beginPath();
    g.moveTo(wrist, -halfWidth(wrist) + 5);
    g.lineTo(shoulder, -halfWidth(shoulder) + 4);
    g.lineTo(shoulder, halfWidth(shoulder) - 4);
    g.lineTo(wrist, halfWidth(wrist) - 5);
    g.quadraticCurveTo(32, 0, wrist, -halfWidth(wrist) + 5);
    g.fill();

    const sleek = coat.long < 1;
    for (let i = 0; i < HAIRS.arm; i++) {
      const x = 40 + (i / HAIRS.arm) * 600 + random() * 7;
      const q = random() * 2 - 1;
      const v = Math.sign(q) * Math.abs(q) ** 0.82; // more of them near the edges
      const clump = clumps(x / 15, v * 2.4 + 9);
      const strand = clumps(x / 6 + 40, v * 6 + 30);
      const splay = Math.sign(v) * Math.abs(v) ** 4;
      const length = (19 + clump * 13 + random() * 9 - (x < 70 ? (70 - x) * 0.12 : 0)) * coat.long;
      const drop =
        (splay * (7 + random() * 9) + (clump - 0.5) * 11 + (strand - 0.5) * 5 + (random() - 0.5) * 2) * coat.long;

      const stripe =
        Math.max(0, Math.sin((x + clumps(x / 40, v * 1.5 + 3) * 30) / coat.every)) ** (sleek ? 1.4 : 3) *
        (1 - Math.abs(v) * 0.35);
      const patchy = ((clump - 0.5) * 15 + (strand - 0.5) * 13) * (0.45 + coat.long * 0.55);
      const pale = random() < 0.13;
      const tone =
        coat.tone + coat.span * light(v) + patchy + (random() - 0.5) * 8 - stripe * coat.band + (pale ? 13 : 0);
      const saturation = coat.saturation * (pale ? 0.9 : 0.94 + random() * 0.12);
      hair(
        x,
        v * (halfWidth(x) - 1),
        length,
        drop,
        (clump - 0.5) * 5 * coat.long,
        0.75 + random() * 0.6,
        `hsla(${coat.hue + clump * 5 - stripe * 3},${saturation}%,${Math.min(93, tone)}%,${pale ? 0.85 : 0.9})`,
      );
    }
  }

  /** Stray hairs past the outline. */
  function paintWisps() {
    for (let i = 0; i < coat.wisps; i++) {
      const x = 44 + random() * 590;
      const side = random() < 0.5 ? -1 : 1;
      const tone = coat.tone + (side < 0 ? 33 + random() * 9 : 9 + random() * 12);
      hair(
        x,
        side * (halfWidth(x) - 2 - random() * 3),
        (15 + random() * 17) * coat.long,
        side * (7 + random() * 11) * coat.long,
        side * 1.5 * coat.long,
        0.55,
        `hsla(${coat.hue + 2},${coat.saturation * 0.95}%,${tone}%,.8)`,
      );
    }
    for (let i = 0; i < 26; i++) {
      const side = random() < 0.5 ? -1 : 1;
      hair(
        -30 + random() * 60,
        side * 25,
        9 + random() * 7,
        side * (3 + random() * 4),
        0,
        0.6,
        `hsla(${coat.paw[0] + 3},${coat.paw[1]}%,${side < 0 ? 93 : 74}%,.85)`,
      );
    }
  }
}
