---
description: Met à jour le catalogue des capes (/capes) depuis NameMC et le Minecraft Wiki, via le MCP brave
---

# Mettre à jour les capes

Ajoute au site les capes officielles parues depuis la dernière synchronisation, rafraîchit le nombre
de joueurs de chacune et calcule les rendus 3D qui manquent. Les fichiers 

- `apps/web/src/lib/data/capes.json`  le catalogue (une fiche par cape, `syncedAt` en tête) 
- `apps/web/static/images/skins/capes/<fichier>.png`  les textures 64 × 32, copiées de NameMC 
- `apps/web/static/images/skins/capes/3d/<id>.webp`  les rendus 3D figés de la vue « 3D  
- `apps/web/scripts/capes/`  les scripts appelés ci-dessous.

NameMC est derrière Cloudflare  `curl` ou `fetch` depuis le terminal reçoivent un 403. Tout ce qui
vient de NameMC passe par le MCP `brave` (navigateur de l'utilisateur). Ouvrir ses propres onglets
en arrière-plan, les refermer à la fin, ne jamais toucher aux autres onglets.

Ne jamais supprimer de fichier pendant cette commande. Les relevés vont dans le scratchpad de la
session, chacun dans un fichier neuf.

## 1. Relever NameMC

1. `new_page` sur `https://namemc.com/capes`, en arrière-plan. Si la page affiche une vérification
   Cloudflare, demander à l'utilisateur de la passer dans Brave, puis recharger.
2. `evaluate_script` sur cet onglet avec
   `sourcePath` = `apps/web/scripts/capes/scrape-namemc.js` (chemin absolu) et
   `filePath` = `<scratchpad>/namemc-capes-<AAAA-MM-JJ>.json`.
   Le script lit chaque carte (identifiant NameMC, nom, nombre de joueurs) puis charge la texture de
   chaque cape par le JSONP `s.namemc.com/i/<id>.js`. Il échoue avec un message clair si la page
   n'est pas la bonne.

## 2. Synchroniser

Depuis `apps/web` 

```sh
node scripts/capes/sync.mjs <scratchpad>/namemc-capes-<date>.json          # rapport, rien n'est écrit
node scripts/capes/sync.mjs <scratchpad>/namemc-capes-<date>.json --write  # applique
```

Lire le rapport avant `--write` 

- Nouvelles capes  leur texture est écrite et une fiche est ajoutée avec `releasedAt`, `category`,
  `description` et `descriptionLong` vides, à remplir à l'étape 3.
- Textures différentes de NameMC  `--write` remplace la texture locale. Si une cape connue
  change de dessin, le signaler à l'utilisateur dans le bilan.
- Capes absentes de NameMC  rien n'est retiré automatiquement. Vérifier sur NameMC (cape renommée,
  identifiant changé) et demander à l'utilisateur avant de retirer une fiche.

## 3. Remplir les fiches des nouvelles capes

Source  le Minecraft Wiki, lu dans Brave (un onglet en arrière-plan sur `https://minecraft.wiki/w/Cape`).
L'API du wiki répond depuis cet onglet, sans blocage 

- dates de sortie  le tableau « Cape release history  de la page Cape (colonnes Java et Bedrock 
  certaines cellules couvrent plusieurs lignes, les résoudre avant de lire) 
- texte de chaque cape 
  `fetch('/api.php?action=query&format=json&redirects=1&prop=extracts&explaintext=1&titles=' + encodeURIComponent('<Nom> Cape'))`
  (une cape par requête  l'API ne renvoie qu'un extrait à la fois) 
- historique précis (date de distribution, retrait) 
  `fetch('/api.php?action=parse&format=json&redirects=1&prop=wikitext&page=<Nom>_Cape')`, section
  `== History ==`.

Les noms NameMC ne suivent pas toujours ceux du wiki 

| NameMC | Minecraft Wiki |
|---|---|
| MineCon 2011 (et les autres années) | MINECON 2011 Cape |
| Mojang (Classic) | Classic Mojang Cape |
| Mojira Moderator | Moderator Cape |
| Scrolls | Scrolls Champion Cape |
| Translator (Chinese) | section de Translator Cape |
| Translator (Japanese) | cheapsh0t's Cape |
| Document | Blueprint Cape |
| Test | API testing capes |

Pour chaque fiche 

- `releasedAt`  la **première** sortie, toutes éditions confondues (une cape sortie sur Bedrock en
  2019 puis sur Java en 2025 prend 2019). Format `AAAA-MM-JJ`, ou `AAAA-MM` / `AAAA` si le wiki n'en
  dit pas plus. Pour une cape personnelle sans date de sortie, la date où elle a été vue sur un
  compte pour la première fois.
- `category`  `event` (événement physique ou en ligne, live, défi communautaire), `ownership`
  (posséder un jeu, se connecter, précommander), `staff` (employés de Mojang), `community`
  (bénévoles et compétitions  traducteurs, modérateurs, Realms, Scrolls, Cobalt), `personal`
  (donnée à une ou quelques personnes, capes de test).
- `description`  une phrase, ce qu'il fallait faire pour l'avoir (moins de 100 caractères).
- `descriptionLong`  deux ou trois phrases, le dessin de la cape puis comment et quand elle a été
  distribuée. Uniquement des faits du wiki, avec leurs dates  rien d'inventé. Si le wiki ne dit
  pas quelque chose, ne pas le combler.
- L'`id` et le `file` proposés par le script peuvent rester tels quels.

Textes en français, typographie française  guillemets « …  avec espaces insécables, espace
insécable avant `; : ! ?`, apostrophe `’`, pas de tiret cadratin. Les noms de capes, d'événements et
de mises à jour restent en anglais, comme dans le jeu. Passer les textes au skill `no-ai-writing`
(aucun tic de son catalogue).

## 4. Rendus 3D et vérification

Depuis `apps/web` 

```sh
node scripts/capes/render-3d.mjs   # rend les capes sans image (compile l'exemple Rust si besoin)
node scripts/capes/sync.mjs --check
```

`--check` doit répondre « Catalogue complet.   chaque fiche a sa date, sa catégorie, ses deux
descriptions, sa texture et son rendu 3D, sans doublon.

Les rendus utilisent la skin `static/images/skins/PedroKarim64.png`, vue de dos à 210°, rendue 4 fois
plus grande puis réduite (anticrénelage). Les réglages sont en tête de `render-3d.mjs`  après un
changement de réglage, `node scripts/capes/render-3d.mjs --all` refait toutes les images.

## 5. Contrôler la page

`bun run build` puis `node build` (port libre, par exemple `PORT=4319`) dans `apps/web`, et ouvrir
`/capes` dans Brave 

- tri « Plus récentes   les nouvelles capes en tête, à la bonne date 
- vue « 3D   chaque nouveau rendu s'affiche 
- fenêtre de détail d'une nouvelle cape  texte, date, lien NameMC.

## 6. Bilan et commit

Dire à l'utilisateur  les capes ajoutées (nom, date), les textures changées, les capes absentes de
NameMC, et ce qui n'a pas pu être rempli faute de source. Puis un commit, en français, par exemple
`feat(web): capes Aurora et Hero au catalogue` ou `chore(web): compteurs des capes au <date>` quand
seuls les nombres de joueurs ont changé.
