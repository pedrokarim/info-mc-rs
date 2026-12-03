// Lancer avec : node --test src/lib/seed-map-url.test.ts (Node 23.6 ou plus, types retirés à la volée).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readSeedMapLink, stripSeedMapLink } from './seed-map-url.ts';

test('lit la graine et l’édition', () => {
	assert.deepEqual(readSeedMapLink('?seed=-4172144997902289642&edition=bedrock'), {
		seed: '-4172144997902289642',
		edition: 'bedrock',
	});
});

test('accepte l’alias ed et ignore la casse de l’édition', () => {
	assert.deepEqual(readSeedMapLink('?seed=42&ed=JAVA'), { seed: '42', edition: 'java' });
});

test('garde une graine texte, que la carte convertit comme le jeu', () => {
	assert.deepEqual(readSeedMapLink('?seed=Glacier%20Bay'), { seed: 'Glacier Bay', edition: null });
});

test('ignore une édition inconnue', () => {
	assert.deepEqual(readSeedMapLink('?seed=1&edition=pocket'), { seed: '1', edition: null });
});

test('sans graine exploitable, pas de lien', () => {
	assert.equal(readSeedMapLink(''), null);
	assert.equal(readSeedMapLink('?edition=java'), null);
	assert.equal(readSeedMapLink('?seed=%20%20'), null);
	assert.equal(readSeedMapLink(`?seed=${'9'.repeat(65)}`), null);
});

test('retire seulement les paramètres de la carte', () => {
	assert.equal(stripSeedMapLink('?seed=1&edition=java&ref=ascencia-discord'), '?ref=ascencia-discord');
	assert.equal(stripSeedMapLink('?seed=1&ed=bedrock'), '');
	assert.equal(stripSeedMapLink(''), '');
});
