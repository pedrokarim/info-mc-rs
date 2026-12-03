// Lecture minimale d'un PNG (1 à 8 bits, sans entrelacement) vers des pixels RGBA, pour comparer
// deux textures de cape au pixel près sans installer de dépendance.
import { inflateSync } from 'node:zlib';

const SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
const CHANNELS = { 0: 1, 2: 3, 3: 1, 4: 2, 6: 4 };

/** Décode un PNG en `{ width, height, rgba }` ; lève une erreur sur un format non pris en charge. */
export function decodePng(buffer) {
  if (!buffer.subarray(0, 8).equals(SIGNATURE)) throw new Error('pas un PNG');

  let width = 0, height = 0, bitDepth = 0, colorType = 0, interlace = 0;
  let palette = null, transparency = null;
  const idat = [];

  for (let offset = 8; offset < buffer.length; ) {
    const length = buffer.readUInt32BE(offset);
    const type = buffer.toString('ascii', offset + 4, offset + 8);
    const data = buffer.subarray(offset + 8, offset + 8 + length);
    if (type === 'IHDR') {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      bitDepth = data[8];
      colorType = data[9];
      interlace = data[12];
    } else if (type === 'PLTE') palette = data;
    else if (type === 'tRNS') transparency = data;
    else if (type === 'IDAT') idat.push(data);
    else if (type === 'IEND') break;
    offset += 12 + length;
  }

  const lowDepthAllowed = colorType === 0 || colorType === 3;
  if (interlace !== 0 || !(colorType in CHANNELS) || !(bitDepth === 8 || (lowDepthAllowed && [1, 2, 4].includes(bitDepth)))) {
    throw new Error(`PNG non pris en charge (profondeur ${bitDepth}, type ${colorType}, entrelacé ${interlace})`);
  }

  const channels = CHANNELS[colorType];
  const stride = Math.ceil((width * channels * bitDepth) / 8);
  // Écart en octets avec le pixel de gauche pour les filtres : au moins un octet.
  const bpp = Math.max(1, (channels * bitDepth) >> 3);
  const raw = inflateSync(Buffer.concat(idat));
  const pixels = Buffer.alloc(stride * height);

  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    const line = raw.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1));
    for (let x = 0; x < stride; x++) {
      const left = x >= bpp ? pixels[y * stride + x - bpp] : 0;
      const up = y > 0 ? pixels[(y - 1) * stride + x] : 0;
      const upLeft = y > 0 && x >= bpp ? pixels[(y - 1) * stride + x - bpp] : 0;
      let value = line[x];
      if (filter === 1) value += left;
      else if (filter === 2) value += up;
      else if (filter === 3) value += (left + up) >> 1;
      else if (filter === 4) {
        const p = left + up - upLeft;
        const pa = Math.abs(p - left), pb = Math.abs(p - up), pc = Math.abs(p - upLeft);
        value += pa <= pb && pa <= pc ? left : pb <= pc ? up : upLeft;
      }
      pixels[y * stride + x] = value & 0xff;
    }
  }

  // Échantillon n° `index` d'une ligne, pour toutes les profondeurs (1, 2, 4 ou 8 bits).
  const sample = (y, index) => {
    if (bitDepth === 8) return pixels[y * stride + index];
    const bit = index * bitDepth;
    const byte = pixels[y * stride + (bit >> 3)];
    return (byte >> (8 - bitDepth - (bit & 7))) & ((1 << bitDepth) - 1);
  };
  const scale = bitDepth === 8 || colorType === 3 ? 1 : 255 / ((1 << bitDepth) - 1);

  const rgba = Buffer.alloc(width * height * 4);
  for (let i = 0; i < width * height; i++) {
    const y = Math.floor(i / width);
    const s = (i % width) * channels;
    const at = (k) => sample(y, s + k);
    let r, g, b, a = 255;
    if (colorType === 0) {
      const gray = at(0);
      if (transparency && transparency.readUInt16BE(0) === gray) a = 0;
      r = g = b = Math.round(gray * scale);
    }
    else if (colorType === 2) { r = at(0); g = at(1); b = at(2); }
    else if (colorType === 3) {
      const index = at(0);
      r = palette[index * 3]; g = palette[index * 3 + 1]; b = palette[index * 3 + 2];
      a = transparency && index < transparency.length ? transparency[index] : 255;
    } else if (colorType === 4) { r = g = b = at(0); a = at(1); }
    else { r = at(0); g = at(1); b = at(2); a = at(3); }
    rgba.set([r, g, b, a], i * 4);
  }
  return { width, height, rgba };
}

/**
 * Compte les pixels qui diffèrent entre deux images de même taille. Deux pixels transparents
 * sont égaux quelle que soit leur couleur. Renvoie `null` si les tailles diffèrent.
 */
export function countPixelDifferences(a, b) {
  if (a.width !== b.width || a.height !== b.height) return null;
  let differences = 0;
  for (let i = 0; i < a.rgba.length; i += 4) {
    const alphaA = a.rgba[i + 3], alphaB = b.rgba[i + 3];
    if (alphaA === 0 && alphaB === 0) continue;
    if (alphaA !== alphaB || a.rgba[i] !== b.rgba[i] || a.rgba[i + 1] !== b.rgba[i + 1] || a.rgba[i + 2] !== b.rgba[i + 2]) {
      differences++;
    }
  }
  return differences;
}
