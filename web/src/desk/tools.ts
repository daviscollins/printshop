// The tools that lie around on the desk, and the paint they share. Each one lies along x, centered on 0,0.

export interface Tool {
  length: number;
  thickness: number;
  /** It has words on it, so it doesn't lie upside down. */
  reads?: boolean;
  /** SVG shapes. `color` is a filament that's in the printer. */
  draw: (color: string) => string;
}

/** Gradients from top to bottom: light, middle, dark, and where the middle is. */
export const PAINTS: Record<string, [string, string, string, number]> = {
  steel: ["#f3f5f6", "#a9afb4", "#686d73", 0.45],
  dark: ["#5a5f66", "#2c3035", "#15171a", 0.4],
  yellow: ["#ffe27a", "#eeb92c", "#a87812", 0.5],
  red: ["#ff7a66", "#d42b20", "#8b130d", 0.45],
  white: ["#fff", "#dfe3e6", "#9aa1a8", 0.55],
  teal: ["#7fe3df", "#1d9ca3", "#0a5861", 0.45],
  brass: ["#ffe9a8", "#cf9a35", "#7d5413", 0.5],
  green: ["#a6d977", "#6fb544", "#4a8f2f", 0.5],
};

const HONEYCOMB = Array.from(
  { length: 9 },
  (_, i) =>
    `<path d="M${-12 + i * 8.5} ${i % 2 ? -2.2 : 2.2}l2.6-1.5 2.6 1.5v3l-2.6 1.5-2.6-1.5z" transform="translate(0 -1.5)"/>`,
).join("");

export const TOOLS = {
  cutters: {
    length: 168,
    thickness: 74,
    draw: () =>
      `<path d="M-20-3Q-52-19-82-4L-80-1-22 5z" fill="url(#tool-steel)"/><path d="M-20 5Q-52 20-82 3L-80 0-22-3z" fill="url(#tool-steel)"/><path d="M-80-.5-34 0" stroke="#2a2d31" stroke-width="1.2"/><g fill="none" stroke-linecap="round"><path d="M-8 5C14 16 40 30 76 27" stroke="#0e1012" stroke-width="15"/><path d="M-8-5C14-16 40-30 76-27" stroke="#0e1012" stroke-width="15"/><path d="M-8 5C14 16 40 30 76 27" stroke="#2f3338" stroke-width="12.5"/><path d="M-8-5C14-16 40-30 76-27" stroke="#33373c" stroke-width="12.5"/><path d="M4-14.5C22-23 46-32.5 74-30.5M4 7.5C22 16 46 25.5 74 23.5" stroke="#fff" stroke-opacity=".28" stroke-width="2.2"/></g><path d="M-7-13 1-17 6-4-3 0zM-7 13 1 17 6 4-3 0z" fill="#e8641f"/><circle cx="-17" r="9.5" fill="url(#tool-steel)"/><circle cx="-17" r="4" fill="#5b6066"/><path d="M-20-1.5l6 3" stroke="#24272a" stroke-width="1.5"/>`,
  },
  marker: {
    length: 128,
    thickness: 16,
    draw: () =>
      `<rect x="-64" y="-7.5" width="76" height="15" rx="4" fill="url(#tool-white)"/><rect x="8" y="-8" width="52" height="16" rx="4.5" fill="url(#tool-dark)"/><path d="M58-5h5q2 5 0 10h-5z" fill="#17191c"/><rect x="24" y="-11" width="33" height="4" rx="2" fill="#33373c"/><path d="M-52-1.5h34M-52 2.5h22" stroke="#33373c" stroke-opacity=".55" stroke-width="1.6" stroke-linecap="round"/>`,
  },
  pencil: {
    length: 136,
    thickness: 9,
    draw: () =>
      `<path d="M-50-4.5H46v9H-50z" fill="url(#tool-yellow)"/><path d="M-50-1.5H46M-50 1.5H46" stroke="#7a5200" stroke-opacity=".35"/><path d="M-50-4.5-66 0l16 4.5z" fill="#ecd0a2"/><path d="M-61-1.5-67 0l6 1.5z" fill="#26282b"/><path d="M46-4.8h10v9.6H46z" fill="url(#tool-steel)"/><path d="M56-4.5h8q3 4.5 0 9h-8z" fill="#e58f8b"/>`,
  },
  glue: {
    length: 112,
    thickness: 27,
    reads: true,
    draw: () =>
      `<path d="M-56-13V13L16 8.5V-8.5z" fill="url(#tool-white)"/><path d="M-46-12.3V12.3L6 9.2V-9.2z" fill="#f4c81f"/><path d="M-46-12.3V-5L6-3.5V-9.2z" fill="#fff" fill-opacity=".3"/><text x="-20" y="4.5" text-anchor="middle" font-family="system-ui,sans-serif" font-size="12" font-weight="800" fill="#b3140f">GLUE</text><path d="M-56-13v26M-53.5-12.8v25.6" stroke="#8c9298" stroke-width="1.2"/><path d="M16-9.5h8L54-4.5q4 4.5 0 9L24 9.5h-8z" fill="url(#tool-red)"/>`,
  },
  packet: {
    length: 66,
    thickness: 46,
    reads: true,
    draw: () =>
      `<path d="M-32-20-24-21-14-19.5-4-21 7-19.5 18-21 32-19.5 31-10 32.5-1 31 9 32 20 21 19 10 20.5-1 19-12 20.5-23 19-32 20-31 10-32.5 0-31-10z" fill="url(#tool-white)"/><path d="M-26-18v37M27-18.5v37" stroke="#9aa1a8" stroke-dasharray="1.5 1.5"/><g text-anchor="middle" font-family="Georgia,serif" fill="#3c4248"><text y="-3" font-size="8" font-weight="700">SILICA GEL</text><text y="9" font-size="6">DO NOT EAT</text></g><path d="M-18-12Q0-17 19-11" stroke="#fff" stroke-width="2" fill="none"/>`,
  },
  scraper: {
    length: 152,
    thickness: 28,
    draw: () =>
      `<path d="M-76-13.5-52-11V11l-24 2.5z" fill="url(#tool-steel)"/><path d="M-54-12h16L-26-8H62q12 0 12 8t-12 8H-26L-38 12h-16z" fill="url(#tool-dark)"/><g fill="#0d0f11" stroke="#565c63" stroke-width=".6">${HONEYCOMB}</g><circle cx="65" r="3.5" fill="#0c0d0f"/><circle cx="-46" cy="-5.5" r="2.3" fill="url(#tool-steel)"/><circle cx="-46" cy="5.5" r="2.3" fill="url(#tool-steel)"/>`,
  },
  hexkey: {
    length: 98,
    thickness: 34,
    draw: () =>
      `<g fill="none" stroke-linejoin="round" stroke-linecap="round"><path d="M46-13H-34q-10 0-10 10V14" stroke="#3f444a" stroke-width="7"/><path d="M46-13H-34q-10 0-10 10V14" stroke="#a7adb3" stroke-width="4.6"/><path d="M46-14.2H-34q-11 0-11 11V13" stroke="#fff" stroke-opacity=".7" stroke-width="1.2"/></g>`,
  },
  tweezers: {
    length: 132,
    thickness: 18,
    draw: () =>
      `<path d="M64-5Q30-11-10-7T-66 0Q-34-1-8-2.5T64 0z" fill="url(#tool-steel)"/><path d="M64 5Q30 11-10 7T-66 1Q-34 1.5-8 3T64 0z" fill="#8a9096"/><path d="M8-6.5h24M10-4.5h20" stroke="#5c6167" stroke-width="1"/><path d="M60-5.5h6v11h-6z" fill="url(#tool-steel)"/>`,
  },
  driver: {
    length: 142,
    thickness: 18,
    draw: () =>
      `<path d="M-70-2.5l8 .5H-2V2.5H-62l-8 .5z" fill="url(#tool-steel)"/><path d="M-4-5h8Q10-9 20-9H62q8 0 8 9t-8 9H20Q10 9 4 5h-8z" fill="url(#tool-teal)"/><path d="M20-5.5H62M20 0H66M20 5.5H62" stroke="#063f46" stroke-opacity=".5" stroke-width="1.6"/><path d="M20-7H61" stroke="#fff" stroke-opacity=".5" stroke-width="1.5"/>`,
  },
  tape: {
    length: 62,
    thickness: 62,
    draw: () =>
      `<circle r="30" fill="#d8cfae"/><circle r="30" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="1.5"/><g fill="none" stroke="#8d8158" stroke-opacity=".35"><circle r="27"/><circle r="24"/></g><circle r="20.5" fill="#e9edf0" /><circle r="20.5" fill="none" stroke="#7b8288" stroke-width="1.2"/><circle r="14" fill="#1a1b1d"/><path d="M-26-10A28 28 0 0 1-4-27.5" stroke="#fff" stroke-width="3" stroke-opacity=".6" fill="none" stroke-linecap="round"/><path d="M8 29 34 24l3 6-24 4z" fill="#e6deb9" fill-opacity=".85"/>`,
  },
  nozzle: {
    length: 36,
    thickness: 24,
    draw: () =>
      `<path d="M-17-7H-3V7h-14z" fill="url(#tool-brass)"/><path d="M-14.5-7v14M-11.5-7v14M-8.5-7v14M-5.5-7v14" stroke="#6b450c" stroke-opacity=".6"/><path d="M-3-11H8V11H-3z" fill="url(#tool-brass)"/><path d="M-3-4H8M-3 4H8" stroke="#6b450c" stroke-opacity=".5"/><path d="M8-7 16-1.5v3L8 7z" fill="url(#tool-brass)"/>`,
  },
  scrap: {
    length: 52,
    thickness: 38,
    draw: color =>
      `<g fill="none" stroke-linecap="round" stroke-linejoin="round"><path d="M-22 9C-18-16-2-18-3-3S-22 14-10 14 8-14 12-12 2 11 12 12 24-2 22-10" stroke="#000" stroke-opacity=".45" stroke-width="7.5"/><path d="M-22 9C-18-16-2-18-3-3S-22 14-10 14 8-14 12-12 2 11 12 12 24-2 22-10" stroke="${color}" stroke-width="5.5"/><path d="M-21 6C-17-15-4-17-4-5M-9 13C2 12 7-12 11-12.5M13 11.5C20 11 22 0 21.5-9" stroke="#fff" stroke-opacity=".45" stroke-width="1.5"/></g>`,
  },
} satisfies Record<string, Tool>;

export type ToolName = keyof typeof TOOLS;

export const TREAT = `<path d="M-20 0C-14-13 4-15 12-3Q17-9 21-10 18 0 21 10 17 9 12 3C4 15-14 13-20 0z" fill="#3f7d2c" transform="translate(0 2)"/><path d="M-20 0C-14-13 4-15 12-3Q17-9 21-10 18 0 21 10 17 9 12 3C4 15-14 13-20 0z" fill="url(#tool-green)"/><path d="M-4-7Q0 0-4 7M3-6Q6 0 3 6" stroke="#3b7528" stroke-opacity=".6" stroke-width="1.8" fill="none" stroke-linecap="round"/><circle cx="-12" cy="-2" r="1.5" fill="#2c5a1d"/><path d="M-15-5Q-7-11 4-8" stroke="#fff" stroke-opacity=".55" stroke-width="2" fill="none" stroke-linecap="round"/>`;
