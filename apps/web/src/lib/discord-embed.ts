/**
 * Aperçu Discord d'une page : le « component embed » que Discord dessine à la place de la carte
 * Open Graph quand un lien du site est collé dans une conversation.
 *
 * Doc : https://discord.com/developers/docs/link-previews/component-embeds
 * Le bloc est posé dans le `<head>` au rendu serveur (`SEO.svelte`), dans
 * `<script id="discord:component-embed" type="application/json">`. Si une règle de Discord n'est
 * pas tenue, `serializeEmbed` rend `null` et la page garde sa carte Open Graph : Discord jette
 * le bloc entier, en silence, pour une seule clé de trop.
 *
 * Repris des sites DNA Interactive et Ascencia, qui le font déjà.
 */
import { SITE_URL } from './site';

const TYPE = {
  ActionRow: 1,
  Button: 2,
  Section: 9,
  TextDisplay: 10,
  Thumbnail: 11,
  MediaGallery: 12,
  Separator: 14,
  Container: 17,
} as const;

/** Seul style de bouton admis dans un aperçu : le bouton-lien. */
const LINK_STYLE = 5;

export type TextDisplay = { type: 10; content: string };
export type Thumbnail = { type: 11; media: { url: string }; description?: string };
export type LinkButton = { type: 2; style: 5; url: string; label: string };
export type Section = { type: 9; components: TextDisplay[]; accessory: Thumbnail };
export type MediaGallery = { type: 12; items: { media: { url: string }; description?: string }[] };
export type Separator = { type: 14; divider?: boolean; spacing?: 1 | 2 };
export type ActionRow = { type: 1; components: LinkButton[] };
export type ContainerChild = TextDisplay | Section | MediaGallery | Separator | ActionRow;
export type ComponentEmbed = {
  component: { type: 17; accent_color?: number; components: ContainerChild[] };
};

export const MAX_COMPONENTS = 40;
export const MAX_GALLERY_ITEMS = 10;
export const MAX_BUTTONS = 5;
export const MAX_BYTES = 3000;
const MAX_MEDIA_URL = 2048;
const MAX_LABEL = 80;

/** L'or de la DA (#e0b13c), en entier comme l'attend `accent_color`. */
export const ACCENT_GOLD = 0xe0b13c;
export const ACCENT_OK = 0x55c46a;
export const ACCENT_BAD = 0xd9534f;

// ── Markdown ──────────────────────────────────────────────────────────

/** Caractères qui ouvrent une mise en forme Discord. */
const MARKDOWN_CHARS = /[\\*_~`|>#[\]()<]/g;
const LINE_BREAKS = /\r\n|[\r\n\u2028\u2029]/g;

/**
 * Neutralise le markdown d'un texte libre (pseudo, MOTD, adresse saisie) : un pseudo comme
 * « [gratuit](https://piege.example) » ne doit pas devenir un lien masqué, ni « # Officiel » un
 * titre. Les retours à la ligne deviennent des espaces.
 */
export function escapeMarkdown(value: string): string {
  return value
    .replace(LINE_BREAKS, ' ')
    .replace(/\s+/g, ' ')
    .trim()
    .replace(MARKDOWN_CHARS, (char) => `\\${char}`)
    .replace(/^([-+])/, '\\$1');
}

/** `[texte](url)`, texte échappé et parenthèses de l'adresse encodées. */
export function maskedLink(label: string, url: string): string {
  const safeUrl = url.replace(/\(/g, '%28').replace(/\)/g, '%29').replace(/ /g, '%20');
  return `[${escapeMarkdown(label)}](${safeUrl})`;
}

/** « **Libellé** valeur », les deux parties échappées. */
export function field(label: string, value: string | number): string {
  return `**${escapeMarkdown(label)}** ${escapeMarkdown(String(value))}`;
}

/** Adresse absolue sur le site ; `null` pour ce qui n'est ni http(s) ni un chemin. */
export function absoluteUrl(value: string | null | undefined): string | null {
  if (!value) return null;
  if (/^https?:\/\//i.test(value)) return value;
  if (value.startsWith('/') && !value.startsWith('//')) return `${SITE_URL}${encodeURI(value)}`;
  return null;
}

// ── Validation ────────────────────────────────────────────────────────

function isHttpUrl(value: unknown, maxLength = Number.POSITIVE_INFINITY): boolean {
  if (typeof value !== 'string' || value.length === 0 || value.length > maxLength) return false;
  try {
    const url = new URL(value);
    return url.protocol === 'http:' || url.protocol === 'https:';
  } catch {
    return false;
  }
}

const BUTTON_KEYS = new Set(['type', 'style', 'url', 'label']);

/** Règles de Discord que le bloc enfreint ; tableau vide si tout est bon (hors taille). */
export function validateEmbed(embed: ComponentEmbed): string[] {
  const errors: string[] = [];
  const root = embed?.component;
  if (!root || root.type !== TYPE.Container) return ['le premier niveau doit être un Container'];
  if (Object.keys(embed).some((key) => key !== 'component')) errors.push('seule la clé « component » est admise');
  if (!Array.isArray(root.components) || root.components.length === 0) return ['Container vide'];

  let count = 1;
  let media = 0;
  const checkButton = (b: LinkButton) => {
    count += 1;
    if (Object.keys(b).some((key) => !BUTTON_KEYS.has(key))) errors.push('bouton : clé interdite');
    if (b.type !== TYPE.Button || b.style !== LINK_STYLE) errors.push('bouton : seul le bouton-lien est admis');
    if (!isHttpUrl(b.url)) errors.push(`bouton : adresse invalide ${b.url}`);
    if (!b.label?.trim() || b.label.length > MAX_LABEL) errors.push('bouton : libellé vide ou trop long');
  };

  for (const child of root.components) {
    count += 1;
    switch (child.type) {
      case TYPE.TextDisplay:
        if (!child.content?.trim()) errors.push('texte vide');
        break;
      case TYPE.Section:
        if (child.components.length < 1 || child.components.length > 3) errors.push('une section porte de 1 à 3 textes');
        for (const t of child.components) {
          count += 1;
          if (t.type !== TYPE.TextDisplay || !t.content?.trim()) errors.push('section : texte vide');
        }
        count += 1;
        if (child.accessory?.type !== TYPE.Thumbnail || !isHttpUrl(child.accessory.media?.url, MAX_MEDIA_URL)) {
          errors.push('section : vignette invalide');
        }
        break;
      case TYPE.MediaGallery:
        if (child.items.length < 1) errors.push('galerie vide');
        media += child.items.length;
        for (const item of child.items) {
          if (!isHttpUrl(item.media?.url, MAX_MEDIA_URL)) errors.push('galerie : adresse invalide');
        }
        break;
      case TYPE.ActionRow:
        if (child.components.length < 1 || child.components.length > MAX_BUTTONS) errors.push('rangée : 1 à 5 boutons');
        child.components.forEach(checkButton);
        break;
      case TYPE.Separator:
        break;
      default:
        errors.push(`composant ${(child as { type: number }).type} interdit dans un aperçu`);
    }
  }

  const color = root.accent_color;
  if (color != null && (!Number.isInteger(color) || color < 0 || color > 0xffffff)) errors.push('couleur hors plage');
  if (count > MAX_COMPONENTS) errors.push(`${count} composants, ${MAX_COMPONENTS} au plus`);
  if (media > MAX_GALLERY_ITEMS) errors.push(`${media} médias, ${MAX_GALLERY_ITEMS} au plus`);
  return errors;
}

/**
 * JSON prêt à poser dans `<script type="application/json">`. `<`, `>`, `&`, U+2028 et U+2029
 * sont écrits en `\uXXXX` : aucun texte ne peut fermer la balise, et le JSON reste valide.
 * `null` si une règle de Discord tombe, y compris au-delà de 3 000 octets.
 */
export function serializeEmbed(embed: ComponentEmbed): string | null {
  if (validateEmbed(embed).length > 0) return null;
  const json = JSON.stringify(embed).replace(
    /[<>&\u2028\u2029]/g,
    (char) => `\\u${char.charCodeAt(0).toString(16).padStart(4, '0')}`,
  );
  return new TextEncoder().encode(json).length <= MAX_BYTES ? json : null;
}

// ── Gabarit commun ────────────────────────────────────────────────────

export type PreviewInput = {
  title: string;
  /** Chemin ou adresse de la page : le titre pointe vers elle. */
  url: string;
  description?: string | null;
  /** Lignes de markdown déjà échappées (`field()`), une par ligne. */
  lines?: Array<string | null | undefined | false>;
  /** Petite note grise sous le texte. */
  note?: string | null;
  /** Vignette à droite du texte. */
  thumbnail?: string | null;
  thumbnailAlt?: string;
  /** Grande image sous le texte. */
  image?: string | null;
  imageAlt?: string;
  /** Cinq au plus, les suivants sont ignorés. */
  buttons?: { label: string; url: string }[];
  accent?: number;
};

/**
 *   ## [Titre](url)
 *   Description
 *   **Libellé** valeur
 *   -# Note
 *   [vignette à droite, ou grande image dessous]
 *   ───
 *   [boutons]
 */
export function buildPreviewEmbed(input: PreviewInput): ComponentEmbed {
  const pageUrl = absoluteUrl(input.url) ?? SITE_URL;
  const parts = [`## ${maskedLink(input.title, pageUrl)}`];
  if (input.description) parts.push(escapeMarkdown(input.description));
  for (const line of input.lines ?? []) if (line) parts.push(line);
  if (input.note) parts.push(`-# ${escapeMarkdown(input.note)}`);
  const body: TextDisplay = { type: TYPE.TextDisplay, content: parts.join('\n') };

  const thumb = absoluteUrl(input.thumbnail);
  const children: ContainerChild[] = [
    thumb
      ? {
          type: TYPE.Section,
          components: [body],
          accessory: { type: TYPE.Thumbnail, media: { url: thumb }, ...(input.thumbnailAlt ? { description: input.thumbnailAlt } : {}) },
        }
      : body,
  ];

  const image = absoluteUrl(input.image);
  if (image) {
    children.push({
      type: TYPE.MediaGallery,
      items: [{ media: { url: image }, ...(input.imageAlt ? { description: input.imageAlt } : {}) }],
    });
  }

  const buttons = (input.buttons ?? [])
    .map((b) => ({ label: b.label, url: absoluteUrl(b.url) }))
    .filter((b): b is { label: string; url: string } => !!b.url)
    .slice(0, MAX_BUTTONS);
  if (buttons.length > 0) {
    children.push({ type: TYPE.Separator, divider: true, spacing: 1 });
    children.push({
      type: TYPE.ActionRow,
      components: buttons.map((b) => ({ type: TYPE.Button, style: LINK_STYLE, url: b.url, label: b.label })),
    });
  }

  return {
    component: { type: TYPE.Container, components: children, accent_color: input.accent ?? ACCENT_GOLD },
  };
}

/** Note commune en bas de chaque aperçu. */
export const PREVIEW_NOTE = 'MCInfo · statut des serveurs et skins Minecraft';
