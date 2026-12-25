// Text recognition does much better on large pictures with dark text on white, so screenshots are converted before they're sent.

const isPicture = (file: Blob) =>
  file.type.startsWith("image/") || (file instanceof File && /\.(png|jpe?g|webp|heic)$/i.test(file.name));
/** Darker than this on average is light text on a dark background. */
const DARK = 115;

/** Other files, and pictures this browser can't open, are sent as they are. */
export async function forReading(file: Blob): Promise<Blob> {
  const picture = isPicture(file) ? await createImageBitmap(file).catch(() => null) : null;
  if (!picture) return file;

  const scale = Math.max(1, Math.min(3, 2000 / picture.width, 14_000 / picture.height));
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(picture.width * scale);
  canvas.height = Math.round(picture.height * scale);
  const context = canvas.getContext("2d", { willReadFrequently: true })!;
  context.imageSmoothingQuality = "high";
  context.fillStyle = "#fff";
  context.fillRect(0, 0, canvas.width, canvas.height);
  context.drawImage(picture, 0, 0, canvas.width, canvas.height);
  picture.close();

  const image = context.getImageData(0, 0, canvas.width, canvas.height);
  const pixels = image.data;
  let sum = 0;
  for (let i = 0; i < pixels.length; i += 4) {
    const gray = pixels[i] * 0.3 + pixels[i + 1] * 0.59 + pixels[i + 2] * 0.11;
    pixels[i] = pixels[i + 1] = pixels[i + 2] = gray;
    sum += gray;
  }
  if (sum / (pixels.length / 4) < DARK) {
    for (let i = 0; i < pixels.length; i += 4) pixels[i] = pixels[i + 1] = pixels[i + 2] = 255 - pixels[i];
  }
  context.putImageData(image, 0, 0);
  return new Promise(resolve => canvas.toBlob(png => resolve(png ?? file), "image/png"));
}
