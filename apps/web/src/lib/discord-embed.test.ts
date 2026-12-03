import { describe, expect, it } from 'vitest';
import { buildPreviewEmbed, escapeMarkdown, field, MAX_BYTES, serializeEmbed, validateEmbed } from './discord-embed';

describe('escapeMarkdown', () => {
  it('neutralise un lien masqué et un titre venus d’un pseudo', () => {
    expect(escapeMarkdown('[gratuit](https://piege.example)')).toBe(String.raw`\[gratuit\]\(https://piege.example\)`);
    expect(escapeMarkdown('# Officiel')).toBe(String.raw`\# Officiel`);
  });

  it('remplace les retours à la ligne par une espace', () => {
    expect(escapeMarkdown('ligne 1\nligne 2\u2028ligne 3')).toBe('ligne 1 ligne 2 ligne 3');
  });

  it('échappe un tiret en tête, qui ouvrirait une liste ou une note', () => {
    expect(escapeMarkdown('-# note')).toBe(String.raw`\-\# note`);
  });
});

describe('buildPreviewEmbed', () => {
  it('rend un bloc que Discord accepte, adresses rendues absolues', () => {
    const embed = buildPreviewEmbed({
      title: 'play.hypixel.net',
      url: '/server/play.hypixel.net',
      lines: [field('Joueurs', '27 136 / 200 000')],
      image: '/api/v1/server/play.hypixel.net/card.png?scale=4',
      buttons: [{ label: 'Voir le statut en direct', url: '/server/play.hypixel.net' }],
    });
    expect(validateEmbed(embed)).toEqual([]);
    const json = serializeEmbed(embed);
    expect(json).not.toBeNull();
    expect(json).toContain('https://mcinfo.ascencia.re/server/play.hypixel.net');
  });

  it('pose la vignette dans une section quand il y en a une', () => {
    const embed = buildPreviewEmbed({ title: 'Notch', url: '/player/Notch', thumbnail: '/api/v1/render3d/Notch' });
    expect(embed.component.components[0].type).toBe(9);
  });

  it('garde cinq boutons au plus', () => {
    const buttons = Array.from({ length: 7 }, (_, i) => ({ label: `B${i}`, url: `/b${i}` }));
    const embed = buildPreviewEmbed({ title: 'T', url: '/', buttons });
    const row = embed.component.components.find((c) => c.type === 1);
    expect(row && 'components' in row ? row.components.length : 0).toBe(5);
  });
});

describe('serializeEmbed', () => {
  it('échappe les chevrons : un texte ne peut pas fermer la balise script', () => {
    const json = serializeEmbed(buildPreviewEmbed({ title: '</script><b>', url: '/' }));
    expect(json).not.toContain('</script>');
    expect(json).toContain(String.raw`\u003c`);
  });

  it('refuse un bloc au-delà de 3 000 octets', () => {
    const embed = buildPreviewEmbed({ title: 'T', url: '/', description: 'x'.repeat(MAX_BYTES) });
    expect(serializeEmbed(embed)).toBeNull();
  });

  it('refuse une image qui n’est pas en http(s)', () => {
    const embed = buildPreviewEmbed({ title: 'T', url: '/' });
    embed.component.components.push({ type: 12, items: [{ media: { url: 'data:image/png;base64,AAAA' } }] });
    expect(validateEmbed(embed).length).toBeGreaterThan(0);
  });
});
