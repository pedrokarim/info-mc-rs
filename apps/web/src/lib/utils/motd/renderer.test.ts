import { describe, expect, test } from 'vitest';
import { toLegacy } from './renderer';
import { DEFAULT_STYLE } from './types';
import type { StyledChar } from './types';

const styled = (text: string, style: Partial<typeof DEFAULT_STYLE>): StyledChar[] =>
  [...text].map((char) => ({ char, style: { ...DEFAULT_STYLE, ...style } }));

describe('toLegacy', () => {
  test('revient au style normal avec §r après un passage coloré', () => {
    const chars = [...styled('Mon', { color: '#FF5555', bold: true }), ...styled(' serveur', {})];
    expect(toLegacy(chars)).toBe('§c§lMon§r serveur');
  });

  test('retire le gras sans couleur par §r', () => {
    const chars = [...styled('A', { bold: true }), ...styled('B', {})];
    expect(toLegacy(chars, '&')).toBe('&r&lA&rB');
  });

  test('un texte sans style ne reçoit aucun code', () => {
    expect(toLegacy(styled('Bonjour', {}))).toBe('Bonjour');
  });
});
