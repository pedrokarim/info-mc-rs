/**
 * Mise au format 64 × 64 d'un skin Minecraft, comme le fait le jeu depuis la 1.8.
 *
 * Les skins d'avant la 1.8 font 64 × 32 : pas de seconde couche sur le corps, les bras et les
 * jambes, et un seul bras et une seule jambe, que le jeu recopie en miroir pour le côté gauche.
 * Tout le code de rendu lit les coordonnées d'un 64 × 64 : sans cette conversion, chaque face
 * d'un vieux skin (celui de Notch, par exemple) va chercher ses pixels au mauvais endroit.
 */

/** Recopie une zone en miroir horizontal, comme le jeu pour le bras et la jambe gauches. */
function copyMirrored(
  ctx: CanvasRenderingContext2D,
  sx: number,
  sy: number,
  w: number,
  h: number,
  dx: number,
  dy: number,
) {
  const src = ctx.getImageData(sx, sy, w, h);
  const out = ctx.createImageData(w, h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const from = (y * w + (w - 1 - x)) * 4;
      const to = (y * w + x) * 4;
      for (let c = 0; c < 4; c++) out.data[to + c] = src.data[from + c];
    }
  }
  ctx.putImageData(out, dx, dy);
}

/**
 * Le jeu rend le calque du chapeau d'un vieux skin transparent s'il ne contient aucun pixel
 * transparent : beaucoup de ces skins le remplissaient d'une couleur unie, qui deviendrait un
 * casque plein.
 */
function clearOpaqueHat(ctx: CanvasRenderingContext2D, scale: number) {
  const x = 32 * scale;
  const w = 32 * scale;
  const h = 16 * scale;
  const hat = ctx.getImageData(x, 0, w, h);
  for (let i = 3; i < hat.data.length; i += 4) {
    if (hat.data[i] < 128) return;
  }
  ctx.clearRect(x, 0, w, h);
}

/**
 * Renvoie le skin dans un canevas carré (64 × 64, ou plus pour un skin HD). Un skin déjà carré
 * est recopié tel quel.
 */
export function toModernSkin(img: HTMLImageElement | ImageBitmap): HTMLCanvasElement {
  const width = img.width;
  const legacy = img.height * 2 === width;
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = width;
  const ctx = canvas.getContext('2d', { willReadFrequently: true });
  if (!ctx) return canvas;
  ctx.drawImage(img, 0, 0);
  if (!legacy) return canvas;

  const s = width / 64;
  const mirror = (sx: number, sy: number, w: number, h: number, dx: number, dy: number) =>
    copyMirrored(ctx, sx * s, sy * s, w * s, h * s, dx * s, dy * s);

  // Jambe gauche : dessus, dessous, puis les quatre côtés (extérieur et intérieur échangés).
  mirror(4, 16, 4, 4, 20, 48);
  mirror(8, 16, 4, 4, 24, 48);
  mirror(0, 20, 4, 12, 24, 52);
  mirror(4, 20, 4, 12, 20, 52);
  mirror(8, 20, 4, 12, 16, 52);
  mirror(12, 20, 4, 12, 28, 52);
  // Bras gauche, même découpe.
  mirror(44, 16, 4, 4, 36, 48);
  mirror(48, 16, 4, 4, 40, 48);
  mirror(40, 20, 4, 12, 40, 52);
  mirror(44, 20, 4, 12, 36, 52);
  mirror(48, 20, 4, 12, 32, 52);
  mirror(52, 20, 4, 12, 44, 52);

  clearOpaqueHat(ctx, s);
  return canvas;
}
