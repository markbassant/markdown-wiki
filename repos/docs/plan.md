---
title: Plan
---

# Plan: lokale markdown-wiki (GitHub-achtig, wiki-eerst)

Dit is het projectplan van de markdown-wiki-server, met doelen, principes en mijlpalen.

## 1. Doel

Een generiek systeem dat een directorystructuur met `.md`-bestanden (die ook een git-repo kan zijn) uitleest en presenteert als wiki. De interface voelt als een wiki (zoals Obsidian of de GitHub-wiki), niet als een GitHub-repo met een markdown-viewer.

## 2. Kernprincipes

- **Wiki-eerst**: het hoofdscherm toont de inhoud van een pagina, nooit een bestandslijst
- **GitHub-ideeën als basis**: boomstructuur, sectiepagina's per map, GitHub-flavored markdown
- **`index.md`** heeft dezelfde rol als README's op GitHub: sectiepagina van een map

## 3. Interface

### Hoofdscherm

- Startpagina: `index.md` in de root, direct gerenderd als leesbare pagina
- Fallback: de eerste `.md` in de boom, of een startscherm met "kies een pagina"
- Map openen mét `index.md`: die wordt gerenderd als sectiepagina van de map
- Map zonder `index.md`: de map is puur een navigatiegroep
- Breadcrumbs (`map / submap / pagina`) bovenaan elke pagina

### Zijkbalk

- Volledige bestandsboom van de directorystructuur, inklapbaar
- Mappen fungeren als wiki-secties; op een map klikken klapt open
- Altijd zichtbaar, in- en uitklapbaar

## 4. Functionaliteit

- **Inlezen**: map kiezen; alleen `.md`-bestanden (en `.markdown`)
- **Markdown-rendering**: GitHub-flavored: koppen, lijsten, tabellen, code-blokken, taaklijstjes, links, afbeeldingen, quotes
- **`[[wiki-links]]`**: linken tussen pagina's op bestandsnaam (zonder extensie); ontbrekende pagina's krijgen een "maak deze pagina"-stijl
- **Zoeken**: in bestandsnamen én volledige tekst
- **Backlinks**: onderaan elke pagina, welke pagina's ernaar linken
- **Thema**: donker/licht

## 5. Randvoorwaarden

- Volledig lokaal, geen upload of internet nodig
- **Website met server**: de wiki wordt geserveerd door een kleine lokale server in **Rust**, niet als los HTML-bestand; de server leest de map live uit, dus wijzigingen in bestanden zijn direct zichtbaar
- Werkt met elke willekeurige map, dus ook met een checkout van een git-repo
- **Open source**: de volledige broncode is publiek en hergebruikbaar (geen propriëtaire afhankelijkheid, zoals bij Obsidian); self-contained, zonder verplichte externe diensten

## 6. Open keuzes

- Afbeeldingen uit de map: ook tonen, of alleen tekst?
- ~~Git-informatie~~: afgerond in V3
- ~~Bewerken/opslaan~~: afgerond in V3
- Export als statische site: open idee

## 7. Mijlpalen

- **V1** ✅ *afgerond*: lokale server die de wiki als website toont: map uitlezen, bestandsboom in zijkbalk, `index.md`-sectiepagina's, markdown-rendering, wiki-links (plus backlinks, breadcrumbs en donker/licht thema als bonus); broncode in `~/markdown-wiki`, documentatie in `repos/docs/`
- **V2** ✅ *afgerond*: zoeken in titels, paden en volledige tekst (zoekveld in de zijkbalk, treffers gehighlight in fragmenten)
- **V3** ✅ *afgerond*: git-integratie via de git-cli (branch + laatste commit in de zijkbalk, laatste wijziging per pagina), en volledige editor: pagina's bewerken en aanmaken, ook via klikbare ontbrekende wiki-links; paden gevalideerd
- **V4** ✅ *afgerond*: mermaid-diagrammen: `mermaid` code-blokken worden in de browser gerenderd met lokaal meegeleverde mermaid.js (MIT, geen CDN), thema-bewust (donker/licht), met fallback naar platte code
- **V5** ✅ *afgerond*: knop voor nieuwe pagina/map (➕ Nieuw): formulier met beide opties, namen worden geslugified, paden gevalideerd; net aangemaakte lege mappen tonen een nette "Lege map"-pagina in plaats van 404
- **V6** ✅ *afgerond*: ArchiMate-ondersteuning, twee sporen: (1) handgeschreven views als mermaid-flowchart met vaste laag-conventie (zie [archimate](/page/docs/referentie/archimate.md)), (2) het officiële Open Group Model Exchange-XML-formaat: `.xml`-bestanden in de wikimap worden gescand en als wiki-pagina gerenderd (🗺 in sidebar en maplijsten, alle views als SVG in de browser met de lokale lib archimate-renderer, MIT); herkent de server de XML niet als ArchiMate, dan volgt een nette code-weergave
- **V7** ✅ *afgerond*: git-repo direct als bron: `markdown-wiki <git-url>` herkent http(s)/git@/file-URL's, kloont shallow naar `repos/<naam>` naast de opstartmap, haalt bestaande kloven bij met `git pull --ff-only`; opties `--branch` en `--refresh <sec>`; documentatie en voorbeelden staan in `repos/docs/`
- **V7.1** ✅ *afgerond*: zonder pad-argument start de server standaard met `repos/` naast de opstartmap als wiki-root; een expliciet map- of URL-argument heeft altijd voorrang
- **V8** ✅ *afgerond*: Office-bestanden in de wikimap: `.docx` (📘) en `.xlsx` (📊) worden gescand en als viewer-pagina gerenderd in de browser met lokale open-sourcebibliotheken (docx-preview + JSZip, SheetJS; Apache-2.0/MIT, geen CDN); binaire levering via padgevalideerde `/raw/<pad>`; gekozen voor browser-rendering boven server-side conversie
- **V9** ✅ *afgerond*: de editor is vervangen door EasyMDE (MIT, CodeMirror-gebaseerd, lokaal in `assets/` met Font Awesome-iconen): toolbar met opmaakknoppen, preview en side-by-side, donker/licht thema-bewust; bij opslaan wordt de textarea vóór de POST gesynchroniseerd; ontbreekt de bibliotheek, dan volgt de oude platte textarea als fallback
- **V10** ✅ *afgerond*: tweede editor naar keuze: de knop **📝 Toast UI** opent dezelfde editpagina met de Toast UI Editor (MIT, lokaal in `assets/`, met Nederlandse interface via de meegeleverde i18n en een apart donker thema-bestand): markdown-modus met side-by-side preview, wisselen tussen EasyMDE en Toast UI via een link in de editorbalk; opslaan loopt via dezelfde route, en ontbreken de assets dan volgt de platte textarea als fallback (V10.1-fix: het npm-buildbestand bleek niet zelfstandig bruikbaar in de browser omdat ProseMirror als externe browserglobal werd verwacht; vervangen door de officieel zelfstandige `toastui-editor-all`-build, zelfde versie en licentie)
- **V11** ✅ *afgerond*: docx naar markdown: op elke 📘 docx-viewerpagina een knop **📝 Markdown-versie maken** die het document in de browser converteert met mammoth (Apache-2.0, lokaal in `assets/`), opslaat als `naam.md` naast het origineel (via de bestaande opslaan-route) en meteen opent in de editor; bestaat het doelbestand al, dan vraagt een bevestiging vóór overschrijven; inline-afbeeldingen worden weggelaten (de markdown blijft compact); het originele docx blijft onaangeroerd; conversie in de browser past bij het docx/xlsx-viewerpatroon, dus de Rust-server blijft conversievrij
- **V12** ✅ *afgerond*: PDF-ondersteuning: `.pdf`-bestanden worden gescand en verschijnen als 📕 in de zijkbalk en maplijsten, met een viewerpagina die het document in de browser rendert met pdf.js (Apache-2.0, lokaal in `assets/`, inclusief worker); levering via de padgevalideerde `/raw/<pad>` met mimetype `application/pdf`; op elke pdf-pagina dezelfde knop **📝 Markdown-versie maken** als bij docx: tekstextractie met pdf.js, koppen afgeleid uit lettergrootte t.o.v. de meest voorkomende regelhoogte (`#`/`##`/`###`), opgeslagen als `naam.md` naast het origineel en meteen in de editor; eerlijke beperking: een pdf heeft geen semantische structuur, dus koppen/lijsten/kolommen zijn schattingen die in de editor worden opgeschoond
- **V13** ✅ *afgerond*: statische site genereren: de knop **🌐 Statische site** in de paginabalk (route `/export`) schrijft de complete wiki als zelfstandige website naar de buurmap `site/` naast de wiki-root; elke markdown-pagina wordt `.html` (hergebruik van de bestaande renderers), mappen krijgen een `index.html`-overzicht (`index.md` heeft voorrang), bijlagen (pdf/docx/xlsx/xml) worden gekopieerd met hun viewerpagina ernaast, `assets/` gaat mee zodat de site ook offline werkt; alle interne links worden herschreven naar relatieve paden, editknoppen en de conversieknop vervallen (server-only), het zoekveld wordt een link naar `zoek.html` met een inline zoekindex (`zoekdata.js`, werkt ook vanaf schijf); een nieuwe export vervangt de vorige `site/`-map volledig
- **V14** ✅ *afgerond*: importeren: de knop **📥 Importeren** naast ➕ Nieuw op elke contentpagina (route `/import`, `GET` geeft een formulier) om een bestaand bestand rechtstreeks in de wikimap te zetten; de browser stuurt het bestand als `POST` met de ruwe bytes (max 16 MB, client-side gecheckt), de server sanitisatieert de naam via `slugify_file` (spaties worden streepjes, max één punt) en valideert de doelmap; alleen de bestaande whitelist is toegestaan: `.md`, `.markdown`, `.xml`, `.docx`, `.xlsx`, `.pdf`; na succes stuurt de JavaScript de browser door naar de nieuwe pagina (pdf/docx/xlsx/xml openen direct in hun viewer, md is bewerkbaar); editpagina's hebben de knop niet
- **Code-refactor** ✅ *afgerond*: de inmiddels ~2600 regels tellende `main.rs` is opsplitsbaar gemaakt in modules zonder gedragsverandering: `model.rs` (Page/DirNode/Wiki + scan), `util.rs` (encoding, slugify, pad-validatie, formulier-parsing), `http.rs` (respond/read_request), `markdown.rs` (rendering, wiki-links, mermaid), `pages.rs` (HTML-renderers + STYLE/SCRIPT), `git.rs`, `search.rs`, `export.rs` en `import.rs`; `main.rs` houdt alleen `main()` + de `handle()`-router over. Bewijs van de zuivere move-refactor: de statische site-export vóór en na de splitsing is byte-identiek (`diff -r`), de build is waarschuwingsvrij en de runtime-smoketests (import-knop, pdf/md-import, `.exe` → 400) zijn ongewijzigd groen

Zie ook [Installatie](/page/docs/installatie.md) en [Architectuur](/page/docs/architectuur.md).
