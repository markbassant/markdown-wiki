# Functionaliteit

## Boom en sectiepagina's (V1)

- Volledige bestandsboom in de zijkbalk, inklapbaar; mappen fungeren als wiki-secties
- `index.md` in een map is de sectiepagina van die map; in de root is het de startpagina
- Mappen zonder `index.md` zijn navigatiegroepen
- Breadcrumbs (`map / submap / pagina`) bovenaan elke pagina
- Donker/licht thema

## Wiki-links en backlinks

- `[[naam]]`, `[[naam|label]]` en `[[map/naam]]` koppelen pagina's
- Ontbrekende doelen zijn klikbaar en openen de editor om de pagina aan te maken
- Wiki-links binnen code blijven letterlijk
- Onderaan elke pagina: terugverwijzingen (backlinks)

## Zoeken (V2)

Zoekveld boven de boom in de zijkbalk. Zoekt hoofdletterongevoelig in paginatitels, bestandspaden en de volledige tekst; treffers worden gehighlight in het fragment.

## Bewerken (V3, V5)

- **✏️ Bewerken** opent de ruwe markdown in een tekstveld; opslaan schrijft direct naar het bestand
- Klik op een rode (nog niet bestaande) wiki-link opent de editor om die pagina aan te maken
- **➕ Nieuw** voor een nieuwe pagina of map (namen worden geslugified)
- Paden worden gevalideerd: `..` en absolute paden worden geweigerd
- Lege mappen tonen een nette "Lege map"-pagina in plaats van 404

## Mermaid-diagrammen (V4)

Code-blokken met taal `mermaid` worden in de browser gerenderd met lokaal meegeleverde mermaid.js (MIT, geen CDN), thema-bewust, met fallback naar platte code als renderen of het bestand ontbreekt.

## ArchiMate (V6)

- `.xml`-bestanden in de wikimap worden gescand en verschijnen als 🗺-item in de zijkbalk en maplijsten
- ArchiMate-exchange-XML wordt als wiki-pagina gerenderd: alle views als SVG in de browser met de lokale `archimate-renderer.min.js`
- Niet-herkende XML volgt een nette code-weergave
- Ruwe XML via `/raw/<pad>.xml` (padgevalideerd)
- Eenvoudigere views kun je ook als mermaid-flowchart schrijven (zie [archimate](/page/docs/referentie/archimate.md))

## Git (V3, V7, V7.1)

- Is de wiki-map een git-checkout, dan toont de server de **branch**, de **laatste commit** en per pagina de **laatste wijziging** (via de `git`-cli)
- `markdown-wiki <git-url>` kloont shallow naar `repos/<naam>` naast de opstartmap; bestaat de kloof al, dan volgt `git pull --ff-only`
- Opties: `--branch <naam>` en `--refresh <sec>` (periodiek pullen)
- **Zonder pad-argument is `repos/` de standaard wiki-root**

Zie [Installatie](/page/docs/installatie.md) voor de start-commando's.
