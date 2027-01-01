// Reads .3mf and .stl files, away from the page so it stays responsive.
// A 3MF is a zip of XML. The XML is scanned by hand, which is far quicker than building a document from it.
import type { Mesh, ModelInfo, ReadRequest, ReadResult } from "./types";

/** A 3×3 rotation and scale, then a position. */
type Transform = number[];
type Entries = (name: string) => Promise<Uint8Array<ArrayBuffer> | null>;

interface Component {
  id: string;
  path?: string;
  transform: Transform;
}
interface ModelObject {
  components: Component[];
  vertices: Float32Array;
  triangles: Uint32Array;
}
interface ModelXml {
  objects: Map<string, ModelObject>;
  items: Component[];
}
interface Placed {
  vertices: Float32Array;
  triangles: Uint32Array;
  transform: Transform;
  /** Which filament, from 0. */
  slot: number;
}

const MAIN_MODEL = "/3D/3dmodel.model";
/** The width of a plate plus the gap to the next, in Bambu Studio's layout. */
const PLATE_SPACING = 307.2;
const MAX_SLOTS = 16;
const IDENTITY: Transform = [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0];

const decoder = new TextDecoder();

// ── Zip ──

const ZIP_END = 0x06054b50;
const ZIP_ENTRY = 0x02014b50;

function unzip(buffer: ArrayBuffer): Entries {
  const view = new DataView(buffer);
  const bytes = new Uint8Array(buffer);
  let end = buffer.byteLength - 22;
  while (end >= 0 && view.getUint32(end, true) !== ZIP_END) end--;
  if (end < 0) throw new Error("not a zip");

  const entries = new Map<string, { compressed: boolean; size: number; offset: number }>();
  let at = view.getUint32(end + 16, true);
  for (let left = view.getUint16(end + 10, true); left > 0 && view.getUint32(at, true) === ZIP_ENTRY; left--) {
    const nameLength = view.getUint16(at + 28, true);
    entries.set("/" + decoder.decode(bytes.subarray(at + 46, at + 46 + nameLength)), {
      compressed: view.getUint16(at + 10, true) !== 0,
      size: view.getUint32(at + 20, true),
      offset: view.getUint32(at + 42, true),
    });
    at += 46 + nameLength + view.getUint16(at + 30, true) + view.getUint16(at + 32, true);
  }

  return async name => {
    const entry = entries.get(name);
    if (!entry) return null;
    const start = entry.offset + 30 + view.getUint16(entry.offset + 26, true) + view.getUint16(entry.offset + 28, true);
    const data = bytes.subarray(start, start + entry.size);
    if (!entry.compressed) return data;
    const stream = new Blob([data]).stream().pipeThrough(new DecompressionStream("deflate-raw"));
    return new Uint8Array(await new Response(stream).arrayBuffer());
  };
}

// ── The model XML ──

/** A list of number triples that grows as it's filled. */
function triples<T extends Float32Array | Uint32Array>(create: (length: number) => T) {
  let data = create(1 << 16);
  let length = 0;
  return {
    push(a: number, b: number, c: number) {
      if (length + 3 > data.length) {
        const bigger = create(data.length * 2);
        bigger.set(data);
        data = bigger;
      }
      data[length++] = a;
      data[length++] = b;
      data[length++] = c;
    },
    done: () => data.slice(0, length) as T,
  };
}

const code = (character: string) => character.charCodeAt(0);
const LT = code("<");
const GT = code(">");
const QUOTE = code('"');
const SLASH = code("/");
const MINUS = code("-");
const PLUS = code("+");
const DOT = code(".");
const ZERO = code("0");
const NINE = code("9");
const LOWER_E = code("e");
const UPPER_E = code("E");
const LOWER_V = code("v");
const LOWER_X = code("x");
const LOWER_Z = code("z");
const isSpace = (c: number) => c === 32 || c === 10 || c === 13 || c === 9;

function parseTransform(text = ""): Transform {
  const numbers = text.trim().split(/\s+/).map(Number);
  return numbers.length === 12 && numbers.every(Number.isFinite) ? numbers : IDENTITY;
}

/** Finds the objects, components and build items in one .model file. */
function scan(xml: Uint8Array): ModelXml {
  const objects: ModelXml["objects"] = new Map();
  const items: Component[] = [];
  let at = 0;
  let open: { id: string; components: Component[] } | null = null;
  let vertices = triples(n => new Float32Array(n));
  let triangles = triples(n => new Uint32Array(n));

  const digits = (start: number) => {
    let n = start;
    while (xml[at] >= ZERO && xml[at] <= NINE) n = n * 10 + xml[at++] - ZERO;
    return n;
  };
  const sign = () => {
    if (xml[at] === MINUS) return (at++, -1);
    if (xml[at] === PLUS) at++;
    return 1;
  };
  const number = () => {
    const s = sign();
    let n = digits(0);
    if (xml[at] === DOT) {
      at++;
      for (let place = 0.1; xml[at] >= ZERO && xml[at] <= NINE; place *= 0.1) n += (xml[at++] - ZERO) * place;
    }
    if (xml[at] === LOWER_E || xml[at] === UPPER_E) {
      at++;
      n *= 10 ** (sign() * digits(0));
    }
    return s * n;
  };
  /** Moves past the next quote. */
  const skipQuote = () => {
    while (xml[at] !== QUOTE) at++;
    at++;
  };
  const isTag = (name: string) => {
    for (let i = 0; i < name.length; i++) if (xml[at + i] !== name.charCodeAt(i)) return false;
    const next = xml[at + name.length];
    return isSpace(next) || next === GT || next === SLASH;
  };
  const attributes = () => {
    const start = at;
    for (let quoted = false; at < xml.length && (quoted || xml[at] !== GT); at++)
      if (xml[at] === QUOTE) quoted = !quoted;
    const found: Record<string, string> = {};
    for (const [, name, value] of decoder.decode(xml.subarray(start, at)).matchAll(/([\w:]+)\s*=\s*"([^"]*)"/g))
      found[name.replace(/^\w+:/, "")] = value;
    return found;
  };
  const component = (a: Record<string, string>): Component => ({
    id: a.objectid,
    path: a.path,
    transform: parseTransform(a.transform),
  });

  const readVertex = () => {
    const position = [0, 0, 0];
    at += "vertex".length;
    while (xml[at] !== GT) {
      const axis = xml[at] - LOWER_X;
      if (axis >= 0 && xml[at] <= LOWER_Z) {
        skipQuote();
        position[axis] = number();
      }
      at++;
    }
    vertices.push(position[0], position[1], position[2]);
  };
  const readTriangle = () => {
    const corners = [0, 0, 0];
    at += "triangle".length;
    while (xml[at] !== GT) {
      const corner = xml[at + 1] - ZERO; // v1, v2 or v3
      if (xml[at] === LOWER_V && corner >= 1 && corner <= 3 && isSpace(xml[at - 1])) {
        skipQuote();
        corners[corner - 1] = number();
      } else if (xml[at] === QUOTE) {
        at++;
        while (xml[at] !== QUOTE) at++;
      }
      at++;
    }
    triangles.push(corners[0], corners[1], corners[2]);
  };

  while (at < xml.length) {
    at = xml.indexOf(LT, at) + 1;
    if (!at) break;
    if (isTag("vertex")) readVertex();
    else if (isTag("triangle")) readTriangle();
    else if (isTag("object")) {
      open = { id: attributes().id, components: [] };
      vertices = triples(n => new Float32Array(n));
      triangles = triples(n => new Uint32Array(n));
    } else if (isTag("/object") && open) {
      objects.set(open.id, { components: open.components, vertices: vertices.done(), triangles: triangles.done() });
      open = null;
    } else if (isTag("component")) open?.components.push(component(attributes()));
    else if (isTag("item")) {
      const a = attributes();
      if (a.printable !== "0") items.push(component(a));
    }
  }
  return { objects, items };
}

/** One transform after another. */
function combine(a: Transform, b: Transform): Transform {
  const out = Array<number>(12);
  for (let row = 0; row < 4; row++)
    for (let col = 0; col < 3; col++) {
      out[row * 3 + col] =
        a[row * 3] * b[col] + a[row * 3 + 1] * b[3 + col] + a[row * 3 + 2] * b[6 + col] + (row === 3 ? b[9 + col] : 0);
    }
  return out;
}

/** Joins everything on a plate into one mesh that's centered and sits on z = 0. */
function pack(parts: Placed[], number = 1, name = ""): Mesh {
  const vertices = new Float32Array(parts.reduce((n, p) => n + p.vertices.length / 3, 0) * 4);
  const triangles = new Uint32Array(parts.reduce((n, p) => n + p.triangles.length, 0));
  const low = [1e9, 1e9, 1e9];
  const high = [-1e9, -1e9, -1e9];
  let vertex = 0;
  let corner = 0;

  for (const { vertices: from, triangles: faces, transform: m, slot } of parts) {
    const base = vertex;
    for (let i = 0; i < from.length; i += 3, vertex++) {
      const x = from[i];
      const y = from[i + 1];
      const z = from[i + 2];
      for (let axis = 0; axis < 3; axis++) {
        const value = x * m[axis] + y * m[3 + axis] + z * m[6 + axis] + m[9 + axis];
        vertices[vertex * 4 + axis] = value;
        if (value < low[axis]) low[axis] = value;
        if (value > high[axis]) high[axis] = value;
      }
      vertices[vertex * 4 + 3] = slot;
    }
    // A mirrored part turns inside out, so its triangles have to go the other way around
    const mirrored =
      m[0] * (m[4] * m[8] - m[5] * m[7]) - m[1] * (m[3] * m[8] - m[5] * m[6]) + m[2] * (m[3] * m[7] - m[4] * m[6]) < 0;
    for (let i = 0; i < faces.length; i += 3) {
      triangles[corner++] = base + faces[i];
      triangles[corner++] = base + faces[i + (mirrored ? 2 : 1)];
      triangles[corner++] = base + faces[i + (mirrored ? 1 : 2)];
    }
  }

  const middleX = (low[0] + high[0]) / 2;
  const middleY = (low[1] + high[1]) / 2;
  const slots = new Set<number>();
  for (let i = 0; i < vertices.length; i += 4) {
    vertices[i] -= middleX;
    vertices[i + 1] -= middleY;
    vertices[i + 2] -= low[2];
    slots.add(vertices[i + 3]);
  }

  let checksum = 7;
  for (const bits of new Uint32Array(vertices.buffer))
    checksum = (Math.imul(checksum ^ bits, 16777619) + (checksum >>> 13)) | 0;

  return {
    number,
    name,
    vertices,
    triangles,
    checksum,
    slots: [...slots].sort((a, b) => a - b),
    size: [high[0] - low[0], high[1] - low[1], high[2] - low[2]],
  };
}

// ── 3MF ──

interface ObjectSettings {
  slot: number;
  parts: Record<string, { skip: boolean; slot: number }>;
}

const metadata = (xml: string, key: string) => xml.match(new RegExp(`key="${key}" value="([^"]*)"`))?.[1];

const ENTITIES: Record<string, string> = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'" };
const unescape = (text: string) => text.replace(/&(amp|lt|gt|quot|apos);/g, (_, name) => ENTITIES[name]);

/** Which filament each object uses, which plate it's on, and what the plates are called. */
function readSettings(xml: string) {
  const objects: Record<string, ObjectSettings> = {};
  for (const [, id, body] of xml.matchAll(/<object id="(\d+)">([\s\S]*?)<\/object>/g)) {
    const slot = Number(metadata(body.split("<part ")[0], "extruder")) || 1;
    const parts: ObjectSettings["parts"] = {};
    for (const [, partId, kind, partBody] of body.matchAll(/<part id="(\d+)" subtype="(\w+)">([\s\S]*?)<\/part>/g)) {
      parts[partId] = { skip: kind !== "normal_part", slot: Number(metadata(partBody, "extruder")) || slot };
    }
    objects[id] = { slot, parts };
  }

  const plates = new Map<string, number>();
  const names = new Map<number, string>();
  let count = 0;
  for (const [, body] of xml.matchAll(/<plate>([\s\S]*?)<\/plate>/g)) {
    count++;
    const plate = Number(metadata(body, "plater_id")) || count;
    names.set(plate, unescape(metadata(body, "plater_name") ?? "").trim());
    for (const [, instance] of body.matchAll(/<model_instance>([\s\S]*?)<\/model_instance>/g)) {
      plates.set(`${metadata(instance, "object_id")}/${metadata(instance, "instance_id") || 0}`, plate);
    }
  }
  return { objects, plates, names };
}

/** Print settings can be a value, or a list with one for each filament. */
type Setting = string | string[] | undefined;
const single = (value: Setting) => (Array.isArray(value) ? value[0] : value);
const numeric = (value: Setting) => parseFloat(single(value) ?? "");

async function read3mf(buffer: ArrayBuffer): Promise<ModelInfo> {
  const entry = unzip(buffer);
  const text = async (name: string) => decoder.decode((await entry(name)) ?? new Uint8Array());
  const scanned = new Map<string, ModelXml>();
  const model = async (path: string) => {
    let xml = scanned.get(path);
    if (!xml) {
      const bytes = await entry(path);
      xml = bytes ? scan(bytes) : { objects: new Map(), items: [] };
      scanned.set(path, xml);
    }
    return xml;
  };

  const { items } = await model(MAIN_MODEL);
  const settings = readSettings(await text("/Metadata/model_settings.config"));
  let print: Record<string, Setting> = {};
  try {
    print = JSON.parse(await text("/Metadata/project_settings.config"));
  } catch {
    // Not every slicer writes this file
  }

  const plates = new Map<number, Placed[]>();
  const copies: Record<string, number> = {};
  for (const item of items) {
    const copy = copies[item.id] ?? 0;
    copies[item.id] = copy + 1;
    const listed = settings.plates.get(`${item.id}/${copy}`);
    if (settings.plates.size && !listed) continue;

    // Without a list of plates, go by where it is
    const column = Math.max(0, Math.floor(item.transform[9] / PLATE_SPACING));
    const row = Math.max(0, Math.floor(1 - item.transform[10] / PLATE_SPACING));
    const plate = listed ?? 1 + column + 100 * row;
    const placed = plates.get(plate) ?? [];
    plates.set(plate, placed);
    const own = settings.objects[item.id];

    const place = async (path: string, id: string, transform: Transform, slot: number, depth: number) => {
      const object = (await model(path)).objects.get(id);
      if (!object || depth > 8) return;
      if (object.triangles.length)
        placed.push({
          vertices: object.vertices,
          triangles: object.triangles,
          transform,
          slot: Math.min(slot, MAX_SLOTS) - 1,
        });
      for (const c of object.components) {
        const part = depth ? undefined : own?.parts[c.id];
        if (!part?.skip)
          await place(c.path || path, c.id, combine(c.transform, transform), part?.slot || slot, depth + 1);
      }
    };
    await place(item.path || MAIN_MODEL, item.id, item.transform, own?.slot || 1, 0);
  }

  return {
    plates: [...plates]
      .sort(([a], [b]) => a - b)
      .filter(([, parts]) => parts.length)
      // Where a plate is only tells them apart, so without a list they're counted
      .map(([plate, parts], i) => pack(parts, settings.plates.size ? plate : i + 1, settings.names.get(plate))),
    colors: [print.filament_colour ?? []].flat(),
    names: [print.filament_settings_id ?? []].flat(),
    layerHeight: numeric(print.layer_height) || 0.2,
    walls: numeric(print.wall_loops) || 2,
    infill: (numeric(print.sparse_infill_density) || 15) / 100,
    pattern: single(print.sparse_infill_pattern) || "grid",
    vase: single(print.spiral_mode) === "1",
  };
}

// ── STL ──

function stlCorners(buffer: ArrayBuffer): Float32Array {
  const view = new DataView(buffer);
  const count = buffer.byteLength > 84 ? view.getUint32(80, true) : 0;
  if (84 + count * 50 !== buffer.byteLength) {
    // The text kind
    return Float32Array.from(
      [...decoder.decode(buffer).matchAll(/vertex\s+(\S+)\s+(\S+)\s+(\S+)/g)].flatMap(([, x, y, z]) => [
        Number(x),
        Number(y),
        Number(z),
      ]),
    );
  }
  const corners = new Float32Array(count * 9);
  for (let i = 0; i < count; i++)
    for (let k = 0; k < 9; k++) corners[i * 9 + k] = view.getFloat32(96 + i * 50 + k * 4, true);
  return corners;
}

function readStl(buffer: ArrayBuffer): ModelInfo {
  // An STL repeats every corner, so join the ones in the same place
  const corners = stlCorners(buffer);
  const known = new Map<string, number>();
  const vertices: number[] = [];
  const triangles = new Uint32Array(corners.length / 3);
  for (let i = 0; i < triangles.length; i++) {
    const position = corners.subarray(i * 3, i * 3 + 3);
    const key = position.join();
    let index = known.get(key);
    if (index === undefined) {
      index = vertices.length / 3;
      known.set(key, index);
      vertices.push(...position);
    }
    triangles[i] = index;
  }
  return {
    plates: triangles.length
      ? [pack([{ vertices: Float32Array.from(vertices), triangles, transform: IDENTITY, slot: 0 }])]
      : [],
    colors: [],
    names: [],
    layerHeight: 0.2,
    walls: 2,
    infill: 0.15,
    pattern: "grid",
    vase: false,
  };
}

const reply = (result: ReadResult, transfer: Transferable[] = []) => postMessage(result, { transfer });

addEventListener("message", async ({ data: { id, buffer, ext } }: MessageEvent<ReadRequest>) => {
  try {
    const model = ext === "stl" ? readStl(buffer) : await read3mf(buffer);
    if (!model.plates.length) throw new Error("There's no model in that file");
    reply(
      { id, model },
      model.plates.flatMap(p => [p.vertices.buffer, p.triangles.buffer]),
    );
  } catch (e) {
    reply({ id, error: e instanceof Error ? e.message : String(e) });
  }
});
