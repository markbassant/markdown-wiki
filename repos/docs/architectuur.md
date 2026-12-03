# Architectuur

## Kernontwerp

- Eén Rust-binary die tegelijk HTTP-server en wiki-renderer is
- **Geen frameworks**: de HTTP-server is gebouwd met alleen de Rust-standaardbibliotheek (`std::net`), één externe afhankelijkheid: [pulldown-cmark](https://crates.io/crates/pulldown-cmark) 0.12 voor markdown-rendering
- Volledig lokaal: de server luistert alleen op `127.0.0.1` en heeft geen internet nodig
- De broncode is modulair opgebouwd: `main.rs` (opstart + request-router `handle`), `model.rs` (datastructuur + scan van de wikimap), `util.rs` (encoding, pad-validatie, formulieren), `http.rs` (verbindingen), `markdown.rs` (rendering), `pages.rs` (HTML-schillen), `git.rs`, `search.rs`, `export.rs` en `import.rs`

## Verwerking per verzoek

1. De server leest de wikimap **bij elk verzoek opnieuw in**: aanpassingen aan bestanden zijn direct zichtbaar, geen cache of herstart nodig
2. `.md` en `.markdown` worden gerenderd; verborgen mappen/bestanden (beginnend met `.`) worden overgeslagen
3. Wiki-links worden vóór rendering omgezet naar interne padlinks; ontbrekende doelen krijgen een "maak deze pagina"-stijl
4. Backlinks worden per pagina berekend door alle pagina's op inkomende links te scannen

## Git-integratie

Geen git-bibliotheek in het proces: de server roept de **`git`-cli** aan (branch, laatste commit, laatste wijziging per pagina, clone/pull voor repo-URL's). Daarmee breekt de std-only filosofie niet en werkt elke git-versie die op het systeem staat. Zonder git of zonder repo verdwijnen de git-onderdelen stilzwijgend.

## Assets

Lokale bestanden in `assets/` worden geserveerd op `/assets/<bestand>` (JS, CSS, XML, SVG, PNG, JSON), met padvalidatie:

- `mermaid.min.js` (mermaid 11, MIT) voor mermaid-diagrammen
- `archimate-renderer.min.js` (MIT) voor ArchiMate-exchange-XML
- `docx-preview.min.js` + `jszip.min.js` (Apache-2.0/MIT) voor Word-documenten
- `xlsx.full.min.js` (SheetJS, Apache-2.0) voor spreadsheets

Diagramrendering gebeurt **in de browser**; de server levert alleen de rauwe inhoud en de JS-bibliotheken. Geen CDN, geen externe diensten.

## Routes

| Route | Functie |
| --- | --- |
| `/` | startpagina (`index.md`) of startscherm |
| `/page/<pad>` | gerenderde wiki-pagina (`.md` of ArchiMate-XML) |
| `/dir/<pad>` | map openen (sectiepagina of navigatiegroep) |
| `/search?q=<term>` | zoeken in titels, paden en volledige tekst |
| `/edit/<pad>` | editor openen |
| `/raw/<pad>` | ruwe bestanden (.xml, .docx, .xlsx) voor weergave in de browser |
| `/assets/<bestand>` | lokale statische assets |
| `POST /save`, `POST /mkdir` | pagina opslaan, pagina/map aanmaken |

Zie ook [Functionaliteit](/page/docs/functionaliteit.md).
