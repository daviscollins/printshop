// Puts a few models side by side in one picture, standing on one line.

const WIDTH = 900;
const HEIGHT = 300;
/** Any closer to the sides, and the curved edge of the glass smears them. */
const MARGIN = 70;
const KEEP = 60;
const made = new Map<string, Promise<string>>();

async function draw(urls: string[]) {
  const loaded = await Promise.allSettled(
    urls.map(async url => {
      const image = new Image();
      image.src = url;
      await image.decode();
      return image;
    }),
  );
  const images = loaded.flatMap(result => (result.status === "fulfilled" ? result.value : []));
  if (!images.length) return "";
  const canvas = Object.assign(document.createElement("canvas"), { width: WIDTH, height: HEIGHT });
  const pen = canvas.getContext("2d")!;
  pen.imageSmoothingQuality = "high";
  const room = (WIDTH - 2 * MARGIN) / images.length;
  images.forEach((image, i) => {
    const fit = Math.min(HEIGHT / image.naturalHeight, (room * 0.94) / image.naturalWidth);
    const [w, h] = [image.naturalWidth * fit, image.naturalHeight * fit];
    pen.drawImage(image, MARGIN + room * (i + 0.5) - w / 2, HEIGHT - h, w, h);
  });
  return canvas.toDataURL();
}

/** The address of the picture, or "" if none of them could be loaded. */
export function lineUp(urls: string[]) {
  const key = urls.join();
  const known = made.get(key) ?? draw(urls);
  made.delete(key); // and back in as the newest
  made.set(key, known);
  if (made.size > KEEP) made.delete(made.keys().next().value!);
  return known;
}
