#!/usr/bin/env node
// Descarga de la API pública de Roblox (sin iniciar sesión) el perfil, la
// comunidad y los juegos, y los guarda en un JSON que lee la web.
//
//   node scripts/roblox-data.mjs roblox-web/datos.json
//
// Variables opcionales:
//   ROBLOX_USER   (por defecto SecretKcodosz)
//   ROBLOX_GROUP  (por defecto Kcodosz)
//   ROBLOX_API_BASE  una sola dirección para todos los servicios (pruebas)

import { writeFile, rename } from 'node:fs/promises';

const USER = process.env.ROBLOX_USER || 'SecretKcodosz';
const GROUP = process.env.ROBLOX_GROUP || 'Kcodosz';

export function endpoints(base = process.env.ROBLOX_API_BASE) {
  const h = (name) => base || `https://${name}.roblox.com`;
  return { users: h('users'), friends: h('friends'), groups: h('groups'), games: h('games'), thumbnails: h('thumbnails') };
}

async function request(url, what, init = {}, tries = 3) {
  for (let i = 0; i < tries; i++) {
    let res;
    try {
      res = await fetch(url, { ...init, headers: { 'User-Agent': 'KcodoszWeb/1.0', ...(init.headers || {}) }, signal: AbortSignal.timeout(15000) });
    } catch (e) {
      if (i === tries - 1) throw new Error(`${what}: no hay conexión con Roblox (${e.message})`);
      await new Promise((r) => setTimeout(r, 1500 * (i + 1)));
      continue;
    }
    if (res.ok) return res.json();
    // Roblox limita las peticiones: espera y reintenta.
    if ((res.status === 429 || res.status >= 500) && i < tries - 1) {
      await new Promise((r) => setTimeout(r, 2000 * (i + 1)));
      continue;
    }
    throw new Error(`${what}: Roblox respondió con el error ${res.status}`);
  }
}

const soft = async (p) => {
  try {
    return await p;
  } catch {
    return null;
  }
};

export async function collect({ user = USER, group = GROUP, ep = endpoints() } = {}) {
  const out = { generatedAt: new Date().toISOString(), settings: { user, group }, warnings: [] };

  const found = await request(`${ep.users}/v1/usernames/users`, 'Buscar el usuario', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ usernames: [user], excludeBannedUsers: false }),
  });
  const brief = found?.data?.[0];
  if (!brief) throw new Error(`No existe ningún usuario de Roblox llamado «${user}».`);
  const full = (await soft(request(`${ep.users}/v1/users/${brief.id}`, 'Leer el perfil'))) || brief;
  out.profile = {
    id: full.id ?? brief.id,
    name: full.name ?? brief.name,
    displayName: full.displayName ?? brief.displayName ?? '',
    description: full.description ?? '',
    created: full.created ?? '',
    verified: Boolean(full.hasVerifiedBadge ?? brief.hasVerifiedBadge),
  };
  const id = out.profile.id;

  const count = async (path) => (await soft(request(`${ep.friends}/v1/users/${id}/${path}`, 'Contar')))?.count ?? null;
  [out.followers, out.friends, out.following] = await Promise.all([count('followers/count'), count('friends/count'), count('followings/count')]);

  // Comunidad: primero entre las del usuario (prefiere la suya), si no, por búsqueda.
  const wanted = group.trim().toLowerCase();
  const roles = (await soft(request(`${ep.groups}/v2/users/${id}/groups/roles`, 'Leer las comunidades')))?.data || [];
  let gid = roles.filter((m) => (m.group?.name || '').toLowerCase() === wanted).sort((a, b) => (b.role?.rank || 0) - (a.role?.rank || 0))[0]?.group?.id;
  if (!gid && wanted) {
    const s = await soft(request(`${ep.groups}/v1/groups/search?keyword=${encodeURIComponent(group.trim())}&prioritizeExactMatch=true&limit=10`, 'Buscar la comunidad'));
    gid = (s?.data || []).find((g) => (g.name || '').toLowerCase() === wanted)?.id;
  }
  out.group = null;
  if (gid) {
    const g = await soft(request(`${ep.groups}/v1/groups/${gid}`, 'Leer la comunidad'));
    if (g) {
      out.group = {
        id: g.id,
        name: g.name || group,
        description: g.description || '',
        memberCount: g.memberCount || 0,
        owner: g.owner ? { userId: g.owner.userId, username: g.owner.username, displayName: g.owner.displayName } : null,
        shout: g.shout?.body ? { body: g.shout.body, updated: g.shout.updated || g.shout.created || '' } : null,
        publicEntryAllowed: Boolean(g.publicEntryAllowed),
        verified: Boolean(g.hasVerifiedBadge),
      };
    }
  }
  if (!out.group) out.warnings.push(`No se ha encontrado la comunidad «${group}».`);

  // Juegos públicos del perfil y de la comunidad.
  const list = async (url, what) => (await soft(request(url, what)))?.data || [];
  const refs = (await list(`${ep.games}/v2/users/${id}/games?accessFilter=Public&limit=50&sortOrder=Asc`, 'Leer tus juegos')).map((r) => ({ r, source: 'user' }));
  if (out.group) {
    for (const r of await list(`${ep.games}/v2/groups/${out.group.id}/games?accessFilter=Public&limit=50&sortOrder=Asc`, 'Leer los juegos de la comunidad')) refs.push({ r, source: 'group' });
  }
  const details = [];
  for (let i = 0; i < refs.length; i += 50) {
    const ids = refs.slice(i, i + 50).map((x) => x.r.id).join(',');
    details.push(...((await soft(request(`${ep.games}/v1/games?universeIds=${ids}`, 'Leer las estadísticas')))?.data || []));
  }
  out.games = refs.map(({ r, source }) => {
    const d = details.find((x) => x.id === r.id) || {};
    return {
      id: r.id,
      placeId: d.rootPlaceId || r.rootPlace?.id || 0,
      name: d.name || r.name || 'Juego',
      description: d.description || r.description || '',
      playing: d.playing || 0,
      visits: Math.max(d.visits || 0, r.placeVisits || 0),
      favorites: d.favoritedCount || 0,
      maxPlayers: d.maxPlayers || 0,
      created: d.created || r.created || '',
      updated: d.updated || r.updated || '',
      genre: d.genre && d.genre !== 'All' ? d.genre : '',
      source,
    };
  });

  // Imágenes (las sirve la red de Roblox; la web las enlaza directamente).
  const thumbs = async (path) =>
    ((await soft(request(`${ep.thumbnails}${path}`, 'Leer imágenes')))?.data || []).filter((t) => t.state === 'Completed' && t.imageUrl);
  out.images = { avatar: null, headshot: null, group: null, games: {} };
  out.images.avatar = (await thumbs(`/v1/users/avatar?userIds=${id}&size=720x720&format=Png&isCircular=false`))[0]?.imageUrl || null;
  out.images.headshot = (await thumbs(`/v1/users/avatar-headshot?userIds=${id}&size=420x420&format=Png&isCircular=false`))[0]?.imageUrl || null;
  if (out.group) out.images.group = (await thumbs(`/v1/groups/icons?groupIds=${out.group.id}&size=420x420&format=Png&isCircular=false`))[0]?.imageUrl || null;
  for (let i = 0; i < out.games.length; i += 50) {
    const ids = out.games.slice(i, i + 50).map((g) => g.id).join(',');
    for (const t of await thumbs(`/v1/games/icons?universeIds=${ids}&returnPolicy=PlaceHolder&size=512x512&format=Png&isCircular=false`)) out.images.games[t.targetId] = t.imageUrl;
  }
  return out;
}

async function main() {
  const file = process.argv[2] || 'roblox-web/datos.json';
  const data = await collect();
  await writeFile(`${file}.tmp`, JSON.stringify(data, null, 2));
  await rename(`${file}.tmp`, file);
  console.log(`${data.profile.name}: ${data.games.length} juegos, comunidad ${data.group ? data.group.name : '—'} → ${file}`);
  for (const w of data.warnings) console.warn(`Aviso: ${w}`);
}

if (import.meta.url === `file://${process.argv[1]}`) {
  main().catch((e) => {
    console.error(`Error: ${e.message}`);
    process.exit(1);
  });
}
