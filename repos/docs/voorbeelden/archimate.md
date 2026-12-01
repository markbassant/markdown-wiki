# ArchiMate-voorbeeld

Mermaid kent geen native ArchiMate, maar met flowcharts en vaste laag-conventies maak je herkenbare views. Korte versie; de volledige afspraken staan in de [referentie](/page/docs/referentie/archimate.md).

## Gelaagde view

```mermaid
flowchart TB
  subgraph Bedrijf
    KL("Klant")
    BP["Bestelproces"]
  end
  subgraph Applicatie
    BS["Bestelservice"]
    PS["Betaalservice"]
  end
  subgraph Technologie
    DB[("Besteldatabase")]
  end
  KL --> BP
  BP --> BS
  BS --> PS
  BS -.-> DB
```

Afspraken: **Bedrijf** boven (geel), **Applicatie** midden (groen), **Technologie** onder (blauw, cilinder voor data). `-->` voor gebruik, `-.->` voor toegang tot data.

## Exchange-XML

Wil je het officiële Open Group Model Exchange-formaat gebruiken, dan scrolt de server `.xml`-bestanden in de wikimap op en rendert alle views als SVG in de browser. Een eigen voorbeeld staat in deze map: [documentatie-model.xml](/page/docs/voorbeelden/documentatie-model.xml) (🗺 in de zijkbalk), een klein model van het documentatieproces met de wiki zelf. Daarnaast staat [klant-model.xml](/page/docs/referentie/klant-model.xml) met uitleg op [archimate-exchange](/page/docs/referentie/archimate-exchange.md). De ruwe XML is op te vragen via `/raw/<pad>.xml`.
