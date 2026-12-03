import { describe, expect, it } from 'vitest';
import { lookupTarget } from './lookup';

describe('lookupTarget', () => {
  it('envoie un pseudo vers la fiche joueur', () => {
    expect(lookupTarget(' Notch ')).toEqual({ kind: 'player', value: 'Notch', href: '/player/Notch' });
    expect(lookupTarget('jeb_')?.kind).toBe('player');
  });

  it('envoie un UUID vers la fiche joueur', () => {
    expect(lookupTarget('069a79f4-44e9-4726-a5be-fca90e38aaf5')?.kind).toBe('player');
    expect(lookupTarget('069a79f444e94726a5befca90e38aaf5')?.kind).toBe('player');
  });

  it('envoie une adresse vers la fiche serveur, en minuscules', () => {
    expect(lookupTarget('Play.Hypixel.net')).toEqual({
      kind: 'server',
      value: 'play.hypixel.net',
      href: '/server/play.hypixel.net',
    });
    expect(lookupTarget('172.65.128.35:25565')?.kind).toBe('server');
    expect(lookupTarget('https://2b2t.org/')?.value).toBe('2b2t.org');
  });

  it('ne prend pas un nombre seul pour un pseudo', () => {
    expect(lookupTarget('25565')?.kind).toBe('server');
  });

  it('ignore une saisie vide', () => {
    expect(lookupTarget('   ')).toBeNull();
  });
});
