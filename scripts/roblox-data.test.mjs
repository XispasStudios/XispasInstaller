// Pruebas de roblox-data.mjs contra un servidor local que imita la API de Roblox.
//   node --test scripts/
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { collect, endpoints } from './roblox-data.mjs';
import { mock } from './roblox-mock.mjs';

test('reúne perfil, comunidad, juegos e imágenes', async () => {
  const { server, base } = await mock();
  try {
    const d = await collect({ ep: endpoints(base) });
    assert.equal(d.profile.id, 4242);
    assert.equal(d.profile.description, 'Creador de juegos');
    assert.deepEqual([d.followers, d.friends, d.following], [1520, 87, null], 'un contador que falla no rompe nada');
    assert.equal(d.group.id, 900, 'elige la comunidad propia por nombre');
    assert.equal(d.group.shout.body, '¡Nuevo juego!');
    assert.equal(d.games.length, 2);
    const tycoon = d.games.find((g) => g.id === 22);
    assert.equal(tycoon.source, 'group');
    assert.equal(tycoon.placeId, 222);
    assert.equal(tycoon.favorites, 4100);
    const obby = d.games.find((g) => g.id === 11);
    assert.equal(obby.genre, '', 'el género «All» no se muestra');
    assert.equal(obby.visits, 12500);
    assert.equal(d.images.avatar, 'https://tr.rbxcdn.com/4242.png');
    assert.equal(d.images.games[11], 'https://tr.rbxcdn.com/11.png');
    assert.equal(d.images.games[22], undefined, 'las imágenes pendientes se omiten');
    assert.deepEqual(d.warnings, []);
  } finally {
    server.close();
  }
});

test('sin comunidad: solo los juegos propios y un aviso', async () => {
  const { server, base } = await mock({ withGroup: false });
  try {
    const d = await collect({ ep: endpoints(base) });
    assert.equal(d.group, null);
    assert.equal(d.games.length, 1);
    assert.match(d.warnings[0], /Kcodosz/);
  } finally {
    server.close();
  }
});

test('sin conexión da un error claro', async () => {
  await assert.rejects(collect({ ep: endpoints('http://127.0.0.1:9') }), /Buscar el usuario/);
});
