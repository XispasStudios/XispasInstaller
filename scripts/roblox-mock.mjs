// Servidor local que imita la API pública de Roblox (para las pruebas).
// Las respuestas siguen el formato de la API real; los datos son de ejemplo.
import http from 'node:http';

export function mock({ withGroup = true } = {}) {
  const server = http.createServer((req, res) => {
    const p = req.url.split('?')[0];
    const send = (code, body) => {
      res.writeHead(code, { 'Content-Type': 'application/json' });
      res.end(typeof body === 'string' ? body : JSON.stringify(body));
    };
    const img = (id) => ({ targetId: id, state: 'Completed', imageUrl: `https://tr.rbxcdn.com/${id}.png` });
    const routes = {
      'POST /v1/usernames/users': { data: [{ requestedUsername: 'SecretKcodosz', id: 4242, name: 'SecretKcodosz', displayName: 'Kcodosz', hasVerifiedBadge: false }] },
      'GET /v1/users/4242': { id: 4242, name: 'SecretKcodosz', displayName: 'Kcodosz', description: 'Creador de juegos', created: '2019-03-07T15:20:11.5Z', hasVerifiedBadge: false },
      'GET /v1/users/4242/followers/count': { count: 1520 },
      'GET /v1/users/4242/friends/count': { count: 87 },
      'GET /v2/users/4242/groups/roles': withGroup
        ? { data: [{ group: { id: 777, name: 'Otra' }, role: { rank: 1 } }, { group: { id: 900, name: 'Kcodosz' }, role: { rank: 255 } }] }
        : { data: [] },
      'GET /v1/groups/search': { data: [] },
      'GET /v1/groups/900': { id: 900, name: 'Kcodosz', description: 'La comunidad', memberCount: 3400, owner: { userId: 4242, username: 'SecretKcodosz', displayName: 'Kcodosz' }, shout: { body: '¡Nuevo juego!', updated: '2024-06-01T00:00:00Z' }, publicEntryAllowed: true },
      'GET /v2/users/4242/games': { data: [{ id: 11, name: 'Obby', description: 'Un obby', rootPlace: { id: 111 }, created: '2021-01-01T00:00:00Z', updated: '2024-05-17T10:00:00Z', placeVisits: 12000 }] },
      'GET /v2/groups/900/games': { data: [{ id: 22, name: 'Tycoon', rootPlace: { id: 222 }, placeVisits: 0 }] },
      'GET /v1/games': { data: [{ id: 22, rootPlaceId: 222, name: 'Tycoon Kcodosz', description: 'Construye', playing: 35, visits: 250000, favoritedCount: 4100, maxPlayers: 12, genre: 'Town and City', updated: '2024-07-01T00:00:00Z' }, { id: 11, rootPlaceId: 111, name: 'Obby', playing: 3, visits: 12500, favoritedCount: 310, genre: 'All' }] },
      'GET /v1/users/avatar': { data: [img(4242)] },
      'GET /v1/users/avatar-headshot': { data: [img(4243)] },
      'GET /v1/groups/icons': { data: [img(900)] },
      'GET /v1/games/icons': { data: [img(11), { targetId: 22, state: 'Pending', imageUrl: null }] },
    };
    const body = routes[`${req.method} ${p}`];
    if (body) send(200, body);
    else if (p.endsWith('followings/count')) send(500, 'error');
    else send(404, { errors: [{ message: 'NotFound' }] });
  });
  return new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve({ server, base: `http://127.0.0.1:${server.address().port}` })));
}
