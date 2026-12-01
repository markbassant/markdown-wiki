# ArchiMate: exchange-XML renderen

`.xml`-bestanden in de wikimap worden gescand en verschijnen als 🗺-item in de zijkbalk en maplijsten. Is de XML een ArchiMate-model (Open Group Model Exchange-formaat of Archi-export), dan rendert de pagina alle views als SVG in de browser met `assets/archimate-renderer.min.js` (MIT, lokaal, geen CDN). Herkent de server de XML niet als ArchiMate, dan wordt de ruwe inhoud als codeblok getoond.

## Zelf gebruiken

1. Zet een `.archimate`-export (Model Exchange-XML) in de wiki-map, of gebruik de ➕ Nieuw-knop en drop het bestand ernaast de .md-bestanden
2. Is de XML een ArchiMate-model (exchange-formaat of met `archimate:`-typen), dan rendert de pagina alle views automatisch
3. De view-namen (en ids) vind je in de XML onder `<view ...>`

## Modelleren

- **[archi-online](https://archi-online.com/)**: volledige web-based ArchiMate-editor (client-side, niets verlaat je browser), importeert én exporteert **Open Exchange XML** én native `.archimate`
- Werkgang: model daar -> exporteer als Open Exchange XML -> drop het bestand in de wiki-map -> de wiki rendert het
- Let op: de native `.archimate`-export van Archi/archi-online is een zip met EMF-XML; die rendert de wiki niet. Gebruik dus altijd de *Open Exchange XML*-export
