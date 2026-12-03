<script lang="ts">
  import SEO from '$lib/components/SEO.svelte';
  import PageHeader from '$lib/components/ui/PageHeader.svelte';
  import CopyButton from '$lib/components/ui/CopyButton.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { SITE_URL } from '$lib/site';

  type Param = { name: string; where: 'chemin' | 'requête'; desc: string };
  type Endpoint = {
    id: string;
    method: 'GET' | 'POST' | 'DELETE';
    path: string;
    desc: string;
    params: Param[];
    /** Chemin d'exemple, sans l'adresse du site. */
    example: string;
    response: string;
  };
  type Section = { id: string; title: string; endpoints: Endpoint[] };

  // Valeurs relevées dans le code de l'API (crates/mc-api) et sur des réponses réelles.
  const sections: Section[] = [
    {
      id: 'serveurs',
      title: 'Serveurs',
      endpoints: [
        {
          id: 'server',
          method: 'GET',
          path: '/api/v1/server/{address}',
          desc: 'Statut d’un serveur Java ou Bedrock à l’instant : joueurs, version, MOTD, icône, latence. Les enregistrements SRV sont suivis.',
          params: [
            { name: 'address', where: 'chemin', desc: 'Adresse du serveur, avec ou sans port : play.hypixel.net, mc.exemple.fr:25566.' },
            { name: 'type', where: 'requête', desc: 'auto (par défaut), java ou bedrock. En auto, Java est essayé d’abord.' },
          ],
          example: '/api/v1/server/play.hypixel.net',
          response: `{
  "online": true,
  "address": { "hostname": "play.hypixel.net", "ip": "172.65.197.160", "port": 25565, "srv_record": false },
  "version": { "name": "Requires MC 1.8 / 1.21", "protocol": 769 },
  "players": { "online": 27303, "max": 200000 },
  "motd": { "raw": "§f …", "clean": "Hypixel Network [1.8/26.3] …", "html": "<span style=…>" },
  "favicon": "data:image/png;base64,…",
  "latency_ms": 100,
  "edition": "java",
  "retrieved_at": "2026-12-03T21:11:42Z",
  "popularity": { "views": 13100, "likes": 0, … }
}`,
        },
        {
          id: 'server-card',
          method: 'GET',
          path: '/api/v1/server/{address}/card.png',
          desc: 'Le serveur en image, tel qu’il apparaît dans la liste multijoueur du jeu : icône, nom, MOTD, joueurs et barres de ping. À poser sur un site ou dans un README.',
          params: [
            { name: 'address', where: 'chemin', desc: 'Adresse du serveur.' },
            { name: 'type', where: 'requête', desc: 'auto (par défaut), java ou bedrock.' },
            { name: 'scale', where: 'requête', desc: 'Échelle de l’interface du jeu, de 1 à 4. À 2 (par défaut), l’image fait 620 × 72.' },
          ],
          example: '/api/v1/server/play.hypixel.net/card.png',
          response: 'image/png',
        },
        {
          id: 'motd-card',
          method: 'GET',
          path: '/api/v1/motd.png',
          desc: 'Aperçu d’un MOTD écrit à la main, dans le même cadre que la liste des serveurs.',
          params: [
            { name: 'text', where: 'requête', desc: 'MOTD en codes § ou &, deux lignes au plus, 512 caractères au plus.' },
            { name: 'name', where: 'requête', desc: 'Nom affiché au-dessus (par défaut : Serveur Minecraft).' },
            { name: 'scale', where: 'requête', desc: 'Échelle, de 1 à 4.' },
          ],
          example: '/api/v1/motd.png?text=%266Mon%20serveur&name=Exemple',
          response: 'image/png',
        },
      ],
    },
    {
      id: 'joueurs',
      title: 'Joueurs',
      endpoints: [
        {
          id: 'player',
          method: 'GET',
          path: '/api/v1/player/{identifier}',
          desc: 'Profil d’un joueur Java : UUID, adresse du skin et modèle de bras, cape Mojang, capes OptiFine et LabyMod.',
          params: [{ name: 'identifier', where: 'chemin', desc: 'Pseudo (3 à 16 caractères) ou UUID, avec ou sans tirets.' }],
          example: '/api/v1/player/Notch',
          response: `{
  "uuid": "069a79f4-44e9-4726-a5be-fca90e38aaf5",
  "username": "Notch",
  "skin": { "url": "http://textures.minecraft.net/texture/2920…", "model": "classic" },
  "cape": null,
  "optifine_cape": { "url": "/api/v1/cape/optifine/Notch", "active": true },
  "labymod_cape": null,
  "retrieved_at": "2026-12-03T21:11:16Z",
  "popularity": { "views": 108, "likes": 0, … }
}`,
        },
      ],
    },
    {
      id: 'rendus',
      title: 'Rendus de skin',
      endpoints: [
        {
          id: 'render',
          method: 'GET',
          path: '/api/v1/render/{identifier}',
          desc: 'Le skin à plat, vu de face : le visage, la tête ou le corps entier.',
          params: [
            { name: 'identifier', where: 'chemin', desc: 'Pseudo ou UUID.' },
            { name: 'type', where: 'requête', desc: 'face, head ou full (par défaut).' },
            { name: 'size', where: 'requête', desc: 'Hauteur en pixels, de 8 à 512 (128 par défaut).' },
            { name: 'overlay', where: 'requête', desc: 'true (par défaut) pour dessiner la seconde couche du skin, false sinon.' },
          ],
          example: '/api/v1/render/Notch?type=face&size=128',
          response: 'image/png',
        },
        {
          id: 'render3d',
          method: 'GET',
          path: '/api/v1/render3d/{identifier}',
          desc: 'Le joueur en 3D, avec sa cape ou des élytres dans le dos.',
          params: [
            { name: 'identifier', where: 'chemin', desc: 'Pseudo ou UUID.' },
            { name: 'width', where: 'requête', desc: 'Largeur, de 8 à 512 (240 par défaut).' },
            { name: 'height', where: 'requête', desc: 'Hauteur, de 8 à 512 (360 par défaut).' },
            { name: 'theta', where: 'requête', desc: 'Rotation autour du joueur, en degrés (30 par défaut).' },
            { name: 'phi', where: 'requête', desc: 'Angle de vue vertical, en degrés (21 par défaut).' },
            { name: 'time', where: 'requête', desc: 'Moment de la marche, qui fixe la position des bras et des jambes (90 par défaut).' },
            { name: 'back', where: 'requête', desc: 'cape (par défaut), elytra ou none.' },
          ],
          example: '/api/v1/render3d/Notch?width=240&height=360&theta=30',
          response: 'image/png',
        },
      ],
    },
    {
      id: 'capes',
      title: 'Capes',
      endpoints: [
        {
          id: 'cape',
          method: 'GET',
          path: '/api/v1/cape/{source}/{identifier}',
          desc: 'La texture d’une cape OptiFine ou LabyMod, servie depuis notre domaine pour qu’une page puisse la charger sans blocage CORS.',
          params: [
            { name: 'source', where: 'chemin', desc: 'optifine ou labymod.' },
            { name: 'identifier', where: 'chemin', desc: 'Pseudo pour OptiFine, UUID pour LabyMod.' },
          ],
          example: '/api/v1/cape/optifine/Notch',
          response: 'image/png',
        },
      ],
    },
    {
      id: 'classements',
      title: 'Classements',
      endpoints: [
        {
          id: 'popular-players',
          method: 'GET',
          path: '/api/v1/popular/players',
          desc: 'Les joueurs les plus consultés ou les plus aimés sur MCInfo.',
          params: [
            { name: 'sort', where: 'requête', desc: 'views (par défaut) ou likes.' },
            { name: 'limit', where: 'requête', desc: 'De 1 à 100 (20 par défaut).' },
            { name: 'offset', where: 'requête', desc: 'Nombre de résultats à sauter, pour paginer (0 par défaut).' },
          ],
          example: '/api/v1/popular/players?limit=10',
          response: `[
  { "uuid": "069a79f4-…", "username": "Notch", "skin_url": "http://textures.minecraft.net/…",
    "skin_model": "classic", "views": 108, "likes": 0, "first_seen_at": "…", "last_seen_at": "…" },
  …
]`,
        },
        {
          id: 'popular-servers',
          method: 'GET',
          path: '/api/v1/popular/servers',
          desc: 'Les serveurs les plus consultés ou les plus aimés, avec leur dernier MOTD connu.',
          params: [
            { name: 'sort', where: 'requête', desc: 'views (par défaut) ou likes.' },
            { name: 'limit', where: 'requête', desc: 'De 1 à 100 (20 par défaut).' },
            { name: 'offset', where: 'requête', desc: 'Nombre de résultats à sauter (0 par défaut).' },
          ],
          example: '/api/v1/popular/servers?limit=10',
          response: `[
  { "address": "play.cubecraft.net", "port": 25565, "edition": "java", "version_name": "CubeCraft",
    "motd_clean": "…", "motd_html": "…", "views": …, "likes": … },
  …
]`,
        },
        {
          id: 'recent-players',
          method: 'GET',
          path: '/api/v1/recent/players',
          desc: 'Les derniers joueurs consultés, du plus récent au plus ancien. Même format que les joueurs populaires.',
          params: [{ name: 'limit', where: 'requête', desc: 'De 1 à 100 (20 par défaut).' }],
          example: '/api/v1/recent/players?limit=5',
          response: '',
        },
        {
          id: 'recent-servers',
          method: 'GET',
          path: '/api/v1/recent/servers',
          desc: 'Les derniers serveurs consultés. Même format que les serveurs populaires.',
          params: [{ name: 'limit', where: 'requête', desc: 'De 1 à 100 (20 par défaut).' }],
          example: '/api/v1/recent/servers?limit=5',
          response: '',
        },
      ],
    },
    {
      id: 'jaime',
      title: 'J’aime',
      endpoints: [
        {
          id: 'like-player',
          method: 'GET',
          path: '/api/v1/player/{uuid}/like',
          desc: 'Dit si l’adresse IP qui appelle a aimé ce joueur. POST ajoute le « J’aime » (201), DELETE le retire (204). Une adresse IP compte une fois ; elle est stockée hachée.',
          params: [{ name: 'uuid', where: 'chemin', desc: 'UUID du joueur.' }],
          example: '/api/v1/player/069a79f4-44e9-4726-a5be-fca90e38aaf5/like',
          response: '{ "liked": false }',
        },
        {
          id: 'like-server',
          method: 'GET',
          path: '/api/v1/server/{address}/like',
          desc: 'La même chose pour un serveur, avec POST et DELETE.',
          params: [{ name: 'address', where: 'chemin', desc: 'Adresse du serveur.' }],
          example: '/api/v1/server/play.hypixel.net/like',
          response: '{ "liked": false }',
        },
      ],
    },
    {
      id: 'etat',
      title: 'État de l’API',
      endpoints: [
        {
          id: 'health',
          method: 'GET',
          path: '/health',
          desc: 'Répond tant que l’API tourne. Pratique pour une sonde de surveillance.',
          params: [],
          example: '/health',
          response: '{ "status": "ok", "version": "0.1.0" }',
        },
      ],
    },
  ];
</script>

<SEO
  title="API Minecraft gratuite : serveurs, skins et capes"
  description="L’API de MCInfo, sans clé : statut d’un serveur Java ou Bedrock, profil d’un joueur, rendus de skin en 2D et en 3D, image de statut, capes OptiFine et LabyMod. JSON et PNG, 100 requêtes par minute."
  canonical="/docs"
  breadcrumbs={[
    { name: 'Accueil', href: '/' },
    { name: 'API', href: '/docs' },
  ]}
/>

<main class="page">
  <PageHeader
    title="API publique"
    crumbs={[{ name: 'Accueil', href: '/' }, { name: 'API' }]}
    lead="Tout ce que le site affiche passe par cette API, et tu peux l’appeler aussi : sans clé ni inscription, depuis un serveur ou directement depuis une page web."
  />

  <dl class="facts terms">
    <dt>Adresse</dt>
    <dd><code>{SITE_URL}</code><CopyButton text={SITE_URL} label="Copier" ariaLabel="Copier l’adresse de l’API" /></dd>
    <dt>Limite</dt>
    <dd>100 requêtes par minute et par adresse IP. Au-delà, la réponse est 429.</dd>
    <dt>Cache</dt>
    <dd>Statut d’un serveur 60 s, profil d’un joueur 5 min, rendus 5 min, capes 1 h.</dd>
    <dt>Formats</dt>
    <dd>JSON pour les données, PNG pour les images. CORS ouvert à tous les sites.</dd>
  </dl>

  <div class="layout">
    <nav class="toc" aria-label="Sommaire de l’API">
      <ul>
        {#each sections as section (section.id)}
          <li><a href="#{section.id}">{section.title}</a></li>
        {/each}
      </ul>
    </nav>

    <div class="sections">
      {#each sections as section (section.id)}
        <section class="page-section" id={section.id} aria-labelledby="{section.id}-title">
          <h2 id="{section.id}-title">{section.title}</h2>

          {#each section.endpoints as ep (ep.id)}
            <article class="endpoint" id={ep.id}>
              <h3>
                <span class="method" data-method={ep.method}>{ep.method}</span>
                <code>{ep.path}</code>
              </h3>
              <p class="desc">{ep.desc}</p>

              {#if ep.params.length > 0}
                <div class="table-wrap">
                  <table>
                    <thead>
                      <tr><th scope="col">Paramètre</th><th scope="col">Où</th><th scope="col">Valeurs</th></tr>
                    </thead>
                    <tbody>
                      {#each ep.params as p (p.name)}
                        <tr>
                          <td><code>{p.name}</code></td>
                          <td class="where">{p.where}</td>
                          <td>{p.desc}</td>
                        </tr>
                      {/each}
                    </tbody>
                  </table>
                </div>
              {/if}

              <div class="example">
                <span class="label">Exemple</span>
                <div class="example-row">
                  <code class="url">{SITE_URL}{ep.example}</code>
                  <CopyButton text={SITE_URL + ep.example} label="Copier" ariaLabel="Copier l’URL d’exemple" />
                  <a class="btn btn-sm" href={SITE_URL + ep.example} target="_blank" rel="noopener noreferrer">
                    <Icon name="external-link" size={16} />Ouvrir
                  </a>
                </div>
              </div>

              {#if ep.response === 'image/png'}
                <p class="returns">Réponse : une image PNG.</p>
              {:else if ep.response}
                <div class="example">
                  <span class="label">Réponse</span>
                  <pre class="code-box">{ep.response}</pre>
                </div>
              {/if}
            </article>
          {/each}
        </section>
      {/each}
    </div>
  </div>
</main>

<style>
  .terms {
    max-width: 880px;
  }

  .terms code {
    overflow-wrap: anywhere;
  }

  .layout {
    display: grid;
    grid-template-columns: minmax(0, 200px) minmax(0, 1fr);
    gap: var(--s6);
    align-items: start;
    margin-top: var(--s7);
  }

  .toc {
    position: sticky;
    top: calc(var(--header-h, 64px) + var(--s4));
  }

  .toc ul {
    display: grid;
    gap: var(--s1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .toc a {
    display: block;
    padding: var(--s2) var(--s3);
    color: var(--muted);
    font-weight: 700;
    text-decoration: none;
  }

  .toc a:hover {
    background: var(--raised);
    color: var(--ink-strong);
  }

  .sections {
    min-width: 0;
  }

  /* La première section ne prend pas la marge des suivantes : la grille la porte déjà. */
  .sections > .page-section:first-child {
    margin-top: 0;
  }

  .sections > .page-section + .page-section {
    margin-top: var(--s7);
  }

  .page-section {
    scroll-margin-top: calc(var(--header-h, 64px) + var(--s4));
  }

  .endpoint {
    display: grid;
    gap: var(--s3);
    min-width: 0;
    padding: var(--s4) 0;
    border-top: 2px solid var(--divider);
    scroll-margin-top: calc(var(--header-h, 64px) + var(--s4));
  }

  .endpoint h3 {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--s2);
    min-width: 0;
  }

  .endpoint h3 code {
    min-width: 0;
    color: var(--ink-strong);
    font-size: 1rem;
    overflow-wrap: anywhere;
  }

  .method {
    font: 700 0.9rem/1 var(--font-ui);
    color: var(--ok);
  }

  .method[data-method='POST'] {
    color: var(--info);
  }

  .method[data-method='DELETE'] {
    color: var(--bad);
  }

  .desc,
  .returns {
    max-width: 72ch;
    color: var(--muted);
    line-height: 1.6;
  }

  .table-wrap {
    min-width: 0;
    overflow-x: auto;
    overflow-y: hidden;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.92rem;
  }

  th,
  td {
    padding: var(--s2) var(--s3) var(--s2) 0;
    border-bottom: 2px solid var(--divider);
    text-align: left;
    vertical-align: top;
  }

  th {
    color: var(--muted);
    font-weight: 700;
  }

  td {
    color: var(--ink);
    line-height: 1.5;
  }

  td:first-child {
    white-space: nowrap;
    color: var(--ink-strong);
  }

  .where {
    color: var(--muted);
    white-space: nowrap;
  }

  .example {
    min-width: 0;
  }

  .example-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
  }

  .url {
    flex: 1 1 320px;
    min-width: 0;
    /* Même hauteur que les boutons .btn-sm voisins : 32 px. */
    min-height: 32px;
    padding: var(--s1) var(--s3);
    background: var(--field);
    border: 2px solid var(--edge);
    box-shadow: var(--bevel-sunken);
    color: var(--ink);
    font-size: 0.85rem;
    line-height: 20px;
    overflow-wrap: anywhere;
  }

  @media (max-width: 900px) {
    .layout {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--s4);
    }

    .toc {
      position: static;
    }

    .toc ul {
      display: flex;
      flex-wrap: wrap;
      gap: var(--s2);
    }

    .toc a {
      padding: var(--s2);
      border: 2px solid var(--edge);
      background: var(--btn);
    }
  }
</style>
