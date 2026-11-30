# ArchiMate-views met mermaid

Mermaid kent geen native ArchiMate, maar met flowcharts + vaste conventies maak je herkenbare ArchiMate-views. De regels hieronder houden de views leesbaar en consistent.

## Conventie

| ArchiMate-laag | Mermaid-vorm | Kleur (`classDef`) |
|---|---|---|
| Bedrijf (business) | afgeronde box of gewone box | geel `#ffffcc`, rand `#d6b656` |
| Applicatie | gewone box | groen `#d5e8d4`, rand `#82b366` |
| Technologie | cilinder `[( )]` voor data, box voor nodes | blauw `#dae8fc`, rand `#6c8ebf` |
| Motivatie (keuze/traject) | hexagon `{{ }}` | roze `#ffcccc` / oranje `#ffe6cc` |

Element-afspraken:

- **Acteur** (persoon/organisatie): afgeronde box `("Klant")`
- **Bedrijfsproces**: gewone box `["Bestelproces"]`
- **Applicatiecomponent/service**: gewone box in de groene laag
- **Dataobject/database**: cilinder `[("Orders")]`
- **Relaties**: `-->` voor gebruik/realisatie, `-.->` voor toegang, `==>` voor strong dependencies
- Gebruik **subgraphs per laag** (Bedrijf boven, Applicatie midden, Technologie onder) en zet `direction TB` in de flowchart

## Voorbeeld 1: gelaagde view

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
    API["API-gateway"]
  end
  KL --> BP
  BP --> BS
  BS --> PS
  BS --> API
  API --> DB
  classDef actor fill:#ffffcc,stroke:#d6b656,color:#333
  classDef app fill:#d5e8d4,stroke:#82b366,color:#333
  classDef tech fill:#dae8fc,stroke:#6c8ebf,color:#333
  class KL actor
  class BP actor
  class BS,PS app
  class DB,API tech
```

## Voorbeeld 2: proces met motivatie

```mermaid
flowchart TB
  DO{{"Digitaal offerteproces"}}
  BP["Offerteproces"]
  DOC[("Offerte (doc)")]
  KL["Klant"]
  KL --> BP
  BP --> DOC
  BP -. realizes .-> DO
  classDef motivatie fill:#ffcccc,stroke:#9673a6,color:#333
  classDef actor fill:#ffffcc,stroke:#d6b656,color:#333
  classDef data fill:#dae8fc,stroke:#6c8ebf,color:#333
  class DO motivatie
  class BP,KL actor
  class DOC data
```

## Tips

- Houd per diagram **één viewtype** aan (gelaagd, proces, of motivatie); meng geen lagen door elkaar zonder subgraphs
- Maximaal ~10 elementen per view, anders splits je in meerdere pagina's en link ze met `[[wiki-links]]`
- Voor de officiële volledige ArchiMate-notatie (alle elementen en views) blijft een echte ArchiMate-tool zoals Archi de standaard; deze conventie is bedoeld voor snel leesbare views in de wiki
