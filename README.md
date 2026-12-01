# markdown-wiki

Wiki-eerst webserver voor een directory met markdown-bestanden. Leest een gewone map (bijvoorbeeld een git-checkout) en presenteert die als wiki: boomstructuur in de zijkbalk, `index.md` als sectiepagina per map, GitHub-flavored markdown, `[[wiki-links]]` en mermaid-diagrammen.

Open source (MIT), zelfstandig, zonder externe diensten. Zie het plan in de canvas "Plan: lokale markdown-wiki".

## Bouwen

```bash
cargo build --release
```

## Gebruik

```bash
./target/release/markdown-wiki <pad-naar-wiki-map> --port 3000
```

Zonder pad-argument serveert de server standaard de map `repos/` naast de opstartmap als wiki-root (V7.1):

```bash
./target/release/markdown-wiki --port 3000
```

Een expliciet pad- of URL-argument heeft altijd voorrang.

Open `http://localhost:3000`. Start de server vanuit de projectmap, zodat `assets/` gevonden wordt.

## Git-repo als bron (V7)

In plaats van een map kun je ook een git-URL opgeven:

```bash
./target/release/markdown-wiki https://github.com/gebruiker/wiki-repo.git --port 3000
```

- De repo wordt shallow gekloond naar `repos/<naam-uit-url>` naast de opstartmap (deze map wordt bij de start aangemaakt)
- Bestaat de kloof al, dan wordt bij de start `git pull --ff-only` gedaan; faalt dat, dan wordt de bestaande kloof gewoon geserveerd
- Opties: `--branch <naam>` en `--refresh <sec>` (periodiek pullen terwijl de server draait)

## Documentatie en voorbeelden

De map `repos/docs` beschrijft het product en bevat levende voorbeelden (mermaid, wiki-links, markdown, ArchiMate, exchange-XML):

```bash
./target/release/markdown-wiki ./repos/docs --port 3000
```

## Office- en PDF-bestanden (V8, V11, V12)

`.docx`-, `.xlsx`- en `.pdf`-bestanden in de wikimap worden gescand en verschijnen als 📘 resp. 📊 en 📕 in de zijkbalk. Openen rendert de inhoud in de browser met lokaal meegeleverde, open-sourcebibliotheken (docx-preview + JSZip voor Word, SheetJS voor Excel, pdf.js voor PDF; MIT/Apache-2.0, geen CDN). De binaire bestanden worden padgevalideerd geleverd via `/raw/<pad>`. Op een docx-pagina maakt de knop **📝 Markdown-versie maken** (mammoth, lokaal, Apache-2.0) een `naam.md` naast het origineel en opent die direct in de editor; op een pdf-pagina werkt dezelfde knop via tekstextractie met pdf.js (koppen afgeleid uit lettergrootte; een pdf heeft geen semantische structuur, dus het resultaat is een startpunt om op te schonen). Voorbeelden staan in `repos/docs/voorbeelden/`.

## Conventies

- `.md` en `.markdown` worden gerenderd; verborgen mappen/bestanden (beginnend met `.`) worden overgeslagen
- `index.md` in een map is de sectiepagina van die map; in de root is het de startpagina
- Mappen zonder `index.md` zijn navigatiegroepen
- `[[naam]]`, `[[naam|label]]` en `[[map/naam]]` koppelen pagina's; ontbrekende doelen zijn klikbaar en openen de editor om de pagina aan te maken
- Wiki-links binnen code (blokken en inline) blijven letterlijk
- Onderaan elke pagina: terugverwijzingen (backlinks)
- De server leest bij elk verzoek opnieuw in: aanpassingen aan bestanden zijn direct zichtbaar
- Luistert alleen op `127.0.0.1`, dus niet bereikbaar van buiten je machine

## Zoeken (V2)

Zoekveld boven de boom in de zijkbalk. Zoekt hoofdletterongevoelig in paginatitels, bestandspaden en de volledige tekst; treffers worden ge-highlight in het fragment.

## Bewerken (V3)

- **✏️ Bewerken** linksboven op elke pagina opent de EasyMDE-editor (toolbar, markdown-highlighting, preview, side-by-side; MIT, lokaal in `assets/`; zonder de assets volgt een platte textarea)
- **📝 Toast UI** opent dezelfde pagina in de Toast UI Editor (markdown-modus, side-by-side preview, Nederlandse interface; MIT, lokaal in `assets/`); via de editorbalk wissel je tussen beide editors
- **Opslaan** schrijft direct naar het bestand en keert terug naar de gerenderde pagina
- Een klik op een rode (nog niet bestaande) wiki-link opent de editor om die pagina aan te maken
- Paden worden gevalideerd: `..` en absolute paden worden geweigerd
- **➕ Nieuw** in de paginabalk opent een formulier voor een nieuwe pagina of een nieuwe map (namen worden geslugified, paden gevalideerd)

## Git (V3, optioneel)

Is de wiki-map een git-checkout, dan toont de server (via de `git`-cli): de huidige **branch** en **laatste commit** in de zijkbalk, en per pagina de **laatste wijziging** (datum + auteur) onder de inhoud. Zonder repo verdwijnen deze regels stilzwijgend.

## Mermaid-diagrammen (V4)

Een code-blok met taal `mermaid` wordt in de browser als diagram gerenderd:

````markdown
```mermaid
graph TD
    A[Start] --> B{Keuze}
    B -->|ja| C[Doorgaan]
    B -->|nee| D[Stop]
```
````

- De server levert `assets/mermaid.min.js` zelf (mermaid 11, MIT-licentie, zie `assets/mermaid-LICENSE`); geen CDN, geen internet nodig
- Het diagram volgt het donker/licht thema van de wiki
- Mermaid-inhoud wordt niet als wiki-link of markdown geïnterpreteerd
- Lukt renderen niet, of ontbreekt het bestand, dan zie je de platte diagramcode als fallback

## Statische assets (V6)

De server serveert bestanden uit `assets/` op `/assets/<bestand>` (JS, CSS, XML, SVG, PNG, JSON), met padvalidatie. Gebruikt voor `mermaid.min.js`, `archimate-renderer.min.js`, de Office- en PDF-viewers (`docx-preview.min.js`, `jszip.min.js`, `xlsx.full.min.js`, `pdf.min.js`, `pdf.worker.min.js`), de docx-naar-markdown-conversie (`mammoth.browser.min.js`) en de editors (`easymde.min.js`, `toastui-editor.min.js`).

## ArchiMate-exchange-XML (V6)

`.xml`-bestanden in de wikimap worden gescand en verschijnen als 🗺-item in de zijkbalk en maplijsten. Is de XML een ArchiMate-model (Open Group Model Exchange-formaat of Archi-export), dan rendert de pagina alle views als SVG in de browser met `assets/archimate-renderer.min.js` (MIT, lokaal, geen CDN). Herkent de server de XML niet als ArchiMate, dan wordt de ruwe inhoud als codeblok getoond. De ruwe XML wordt geleverd via `/raw/<pad>.xml` (padgevalideerd). Eenvoudigere ArchiMate-views kun je ook als mermaid-flowchart schrijven (zie `repos/docs/referentie/archimate.md`).

## Status

- **V1** ✅: boom, sectiepagina's, markdown, wiki-links, backlinks, breadcrumbs, donker/licht thema
- **V2** ✅: zoeken in titels, paden en volledige tekst
- **V3** ✅: git-integratie (branch/commit/laatste wijziging), bewerken en pagina's aanmaken
- **V4** ✅: mermaid-diagrammen, lokaal geleverd met fallback
- **V5** ✅: knop voor nieuwe pagina/map (formulier, pad-validatie, lege mappen tonen netjes)
- **V6** ✅: generieke asset-route en ArchiMate-rendering via exchange-XML (PoC)
- **V7** ✅: git-repo als bron (URL kloont naar `repos/`, `--branch`, `--refresh`, kloonbare repo-URL's als bron)
- **V7.1** ✅: zonder argument is `repos/` de standaard wiki-root
- **V8** ✅: `.docx`/`.xlsx` als viewer-pagina in de browser (docx-preview, SheetJS, lokaal)
- **V9** ✅: EasyMDE-editor met toolbar, highlighting en preview (lokaal, fallback op textarea)
- **V10** ✅: tweede editor naar keuze: Toast UI Editor (MIT, lokaal, Nederlandse interface, donker thema) naast EasyMDE, wisselbaar via de editorbalk
- **V11** ✅: docx naar markdown: knop op docx-pagina's converteert in de browser (mammoth, lokaal) en opent het nieuwe `naam.md` direct in de editor
- **V12** ✅: PDF-viewerpagina's met pdf.js (lokaal, incl. worker) plus dezelfde knop Markdown-versie maken via tekstextractie
- **V13** ✅: knop 🌐 Statische site: genereert de complete wiki als zelfstandige website in de buurmap `site/` (relatieve links, assets mee, client-side zoeken via `zoek.html`)
- **V14** ✅: knop 📥 Importeren naast ➕ Nieuw: zet een bestaand bestand (md/xml/docx/xlsx/pdf, max 16 MB) rechtstreeks in de wikimap met gesanitiseerde naam
