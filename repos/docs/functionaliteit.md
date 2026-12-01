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

## Bewerken (V3, V5, V9, V10)

- **✏️ Bewerken** opent de EasyMDE-editor (MIT, CodeMirror-gebaseerd): toolbar met opmaakknoppen, markdown-syntax-highlighting, preview en side-by-side
- **📝 Toast UI** opent dezelfde pagina in de Toast UI Editor (MIT, lokaal in `assets/`): markdown-modus met side-by-side preview, Nederlandse interface (meegeleverde i18n) en apart donker thema-bestand
- Via de link in de editorbalk wissel je tussen EasyMDE en Toast UI; opslaan verloopt via dezelfde route
- De editors volgen het donker/licht thema van de wiki; ontbreken de assets, dan volgt de platte textarea als fallback
- Opslaan schrijft direct naar het bestand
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

## Office- en PDF-bestanden (V8, V11, V12)

- **📘 `.docx`**-bestanden in de wikimap verschijnen als 📘 in de zijkbalk en maplijsten; openen rendert het document in de browser met de lokale `docx-preview.min.js` (+ `jszip.min.js`)
- **📊 `.xlsx`**-bestanden idem als 📊, gerenderd met de lokale `xlsx.full.min.js` (SheetJS); alle tabbladen worden onder elkaar getoond als tabellen
- **📕 `.pdf`**-bestanden verschijnen als 📕 en worden pagina voor pagina gerenderd met de lokale `pdf.min.js` + `pdf.worker.min.js` (pdf.js)
- Op een docx-pagina maakt de knop **📝 Markdown-versie maken** met mammoth (lokaal, Apache-2.0) een markdownversie: opgeslagen als `naam.md` naast het origineel en direct geopend in de editor; bestaat het bestand al, dan vraagt de browser eerst om bevestiging; inline-afbeeldingen worden weggelaten
- Op een pdf-pagina werkt dezelfde knop via tekstextractie met pdf.js; koppen worden afgeleid uit de lettergrootte, maar een pdf heeft geen semantische structuur, dus het resultaat is een startpunt om in de editor op te schonen
- De binaire bestanden worden geleverd via `/raw/<pad>` (padgevalideerd, juist mimetype)
- Zoeken doorzoekt geen Office- of PDF-bestanden (alleen markdown-pagina's)
- Alles blijft lokaal: geen CDN, geen upload

## Git (V3, V7, V7.1)

- Is de wiki-map een git-checkout, dan toont de server de **branch**, de **laatste commit** en per pagina de **laatste wijziging** (via de `git`-cli)
- `markdown-wiki <git-url>` kloont shallow naar `repos/<naam>` naast de opstartmap; bestaat de kloof al, dan volgt `git pull --ff-only`
- Opties: `--branch <naam>` en `--refresh <sec>` (periodiek pullen)
- **Zonder pad-argument is `repos/` de standaard wiki-root**

## Statische site genereren (V13)

- De knop **🌐 Statische site** in de paginabalk (route `/export`) schrijft de hele wiki als zelfstandige website naar de **buurmap `site/`** naast de wiki-root
- Elke markdown-pagina wordt een `.html`-bestand; mappen krijgen een `index.html`-overzicht (een bestaande `index.md` heeft voorrang); bijlagen (pdf/docx/xlsx/xml) worden gekopieerd met hun viewerpagina ernaast (`naam.pdf.html`); `assets/` gaat mee, dus de site werkt ook offline
- Alle interne links worden herschreven naar **relatieve paden**, zodat de map overal werkt: van schijf, maar ook op elk webadres zonder server
- Editknoppen en de docx/pdf-conversieknop vervallen (die hebben de server nodig); het zoekveld wordt een link naar `zoek.html`, een client-side zoekpagina met inline index (`zoekdata.js`) die ook vanaf schijf werkt
- Een nieuwe export vervangt de vorige `site/`-map volledig; de bronmap wordt nooit aangeroerd

## Importeren (V14)

- De knop **📥 Importeren** naast ➕ Nieuw op elke contentpagina opent een formulier (route `/import`) om een bestaand bestand in de wiki te zetten
- Toegestaan: `.md`, `.markdown`, `.xml`, `.docx`, `.xlsx`, `.pdf` (max 16 MB); andere extensies worden geweigerd
- De bestandsnaam wordt gesanitiseerd: spaties worden streepjes, gevaarlijke tekens vervallen; het bestand komt in de map waar je vandaan kwam
- Na de import ga je direct naar de nieuwe pagina: pdf/docx/xlsx/xml openen in hun viewer, markdown is bewerkbaar

Zie [Installatie](/page/docs/installatie.md) voor de start-commando's.
