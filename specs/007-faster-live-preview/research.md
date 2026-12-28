# Research: Faster Preview of the Running Print

Measured on 2026-12-27, at commit `81170ef`.

## 1. Where does the time go?

Milliseconds, medians. The file is already in the browser, except in the last three columns.

| Stage | Small (0.1 MB, 4k triangles) | Typical (5.3 MB, 305k) | Large (14.7 MB, 851k) | Typical, new shaders | Typical, first time, 100 Mbps | Typical, first time, 20 Mbps |
|---|---|---|---|---|---|---|
| Page starts, up to its first request | 42 | 51 | 52 | 53 | 97 | 288 |
| `/api/state` and `/api/projects` | 29 | 31 | 31 | 42 | 43 | 92 |
| WebGPU device and 14 pipelines | 21 | 24 | 26 | **455** | 28 | 24 |
| Getting the 3MF | 4 | 13 | 29 | 17 | **492** | **2421** |
| Worker: unzip, read, join | 12 | 104 | 273 | 107 | 118 | 134 |
| Buffers, normals, first picture | 17 | 17 | 28 | 12 | 18 | 16 |
| Set wait before the fade (from the first draw) | **251** | **251** | **251** | **252** | **252** | **251** |
| Fade-in | **911** | **901** | **911** | **914** | **908** | **909** |
| **From opening the page to fully visible** | **1281** | **1389** | **1589** | **1858** | **1956** | **4128** |

The rows don't add up to the total: they are medians of separate stages, the first picture is drawn during the set wait, and
small gaps between stages aren't listed.

Inside the worker, for the typical and the large model: unzip 20 and 53, scan the XML 60 and 174, join and checksum 18 and 40.

**What this says**

- On a Mac at home, the set wait and the fade are 1.15 s of 1.4 s (83%). The work is about 0.24 s, and the first picture is
  ready about 0.23 s before the fade even starts.
- `/api/projects` isn't the problem: the real server answers in 7 ms (69 KB).
- Computing normals and uploading don't matter either.
- When the shaders are new to the system, compiling them is the largest piece of work (0.45 s). The slowest is the
  part's own (`fs`), then the mat's (`fsMat`). It happened once by itself, on the rig's very first load: 0.63 s, 2.6 s in all.
- Over a network the download takes over, and it only starts once WebGPU is ready, because `loadModel` awaits `gpu()`
  before it reads the file.

## 2. How it was measured

- WebKit from Safari 27.3 on a Mac mini (M4), in an off-screen window like the one `web/demo/screenshots.swift` uses, with the
  check for hidden windows off so animation frames run at full speed (checked: one every 16.7 ms).
- The built page and the real server's answers, through a stand-in that only passes on GET requests and adds a made-up
  running print. Nothing was written to the installation.
- Hooks around `fetch`, `Worker`, the WebGPU calls and the `in` class, put in from outside. Only the worker was changed, to
  time its own steps.
- The rig is kept outside the repository, in the notes shared by the sessions that worked on this.
- 3 loads each for the first three columns, 4 for the new shaders, and 2 for each network speed. Runs of the
  same case were within 70 ms of each other.
- "New shaders": a harmless line with a new number in every fragment shader on each load, so nothing compiled earlier
  could be used. That is about what an update of printshop's shaders or of Safari brings.
- Networks were imitated with a limit per response and a fixed delay: 8 ms at 100 Mbps, 40 ms at 20 Mbps.

**Not measured**: Safari itself, the owner's own Mac, a phone, real Wi-Fi, and https through Caddy. The owner speaks of a few
seconds, and at home nothing here took that long except the very first load. Time it in Safari on the owner's Mac early in
the work, before relying on these figures.

**Is a kept file really used again?** Yes. The browser's `models` cache is read on a reload (nothing downloaded, 4 to 7 ms).
A first measurement said otherwise, but only because a throwaway data store doesn't keep that cache between loads. A private
window may therefore download it every time.

## 3. What reaches the targets?

Tried on 2026-12-27 in a throwaway copy, with the rig from section 2, 3 loads each. Milliseconds from opening the page to
fully visible:

| | Before | Trial | Target |
|---|---|---|---|
| SC-001 Typical, shown before | 1389 | **558** | 600 |
| SC-002 Large, shown before | 1589 | **753** | 800 |
| SC-003 Typical, new shaders | 1858 | **876** | 1000 |
| SC-004 Typical, first time, 100 Mbps | 1956 | **1114** | 1200 |

- **Decision**: three changes. Fade as soon as the first picture is drawn, fade over 0.3 s, and get and read the file while
  WebGPU is being set up.
- **Rationale**: together they meet every target. The margin is 40 to 125 ms, so nothing slower may be added on the way.
- **Alternatives considered**:
  - Setting up WebGPU when the page starts: not needed, and it would cost pages without a print (FR-008).
  - Leaving out pipelines the desk doesn't use: not needed, and they compile side by side.
  - A smaller file or a rough model first: only helps slow networks, which the owner left out. For later: up to 11 MB of a
    3MF was pictures and other things the preview doesn't use.

## 4. How does the picture look during the shorter fade?

The first picture is a quick one with a hard-edged shadow. The soft average replaces it between its 3rd and 25th sample.
Compared with the final picture (mean difference over the part and its shadow, out of 255):

| After the first picture | 0 ms | 92 ms | 158 ms | 243 ms | 292 ms | 409 ms | 659 ms |
|---|---|---|---|---|---|---|---|
| Difference | 6.5 | 6.4 | 5.5 | 3.2 | 2.3 | 1.2 | 0.7 |

- The part itself stands still and is cut at the right height from the first picture. Only the shadow changes: hard at first,
  still faintly doubled at 0.3 s, soft by about 0.4 s. Before, the 0.25 s wait hid most of this.
- **Decision**: build it plainly, then let the owner judge it in Safari on the dev demo.
- **If the shadow is noticeable**: take several samples in the first frame, so the fade starts on a soft picture. One sample
  took the graphics card 3 to 4 ms with the typical model. This hasn't been tried, and has to stay within the margins above.

## 5. How does the page know the first picture is drawn?

- **Decision**: a new `onshown` option on `ModelView`, called once, right after the first frame is handed to the graphics card.
- **Rationale**: `onsettled` means the final picture (about 1.6 s) and the project previews rely on it. A timer guesses.
- **Consequence**: a preview that's out of sight isn't drawn, so it now fades in when it's first seen, not behind the scenes.
- The cut is set before the first frame: the effect in `LivePrint` runs before the next animation frame. The trial's first
  picture was cut correctly.

## 6. How is it timed on the owner's Mac?

- **Decision**: the dev demo's scene bar says how long the part took to be fully visible. The demo has it, the real page doesn't.
- **Rationale**: it's the only way to get a figure from the owner's own Safari without asking them to open developer tools.
- **Limit**: the demo's models are small, and it has no server. The large ones are timed with the rig, which is kept outside
  the repository because it reads a real installation.

## 7. As built

Timed on 2026-12-27 with the rig, medians of 5 loads for each case, milliseconds from opening the page to fully visible:

| | Before | Built | Target |
|---|---|---|---|
| SC-001 Typical, shown before | 1454 | **577** | 600 |
| SC-002 Large, shown before | 1589 (3 loads) | **758** | 800 |
| SC-003 Typical, new shaders | 1858 (4 loads) | **872** | 1000 |
| SC-004 Typical, first time, 100 Mbps | 1956 (2 loads) | **1118** | 1200 |

- SC-005: the final picture of the typical model is the same before and after, pixel for pixel.
- SC-006: the place for the part, which comes with the printer panel once both lists are in, is there after 92 ms before and
  after.
- SC-007, and the shadow (section 4): the owner tried it on the dev demo and approved it as it is.
