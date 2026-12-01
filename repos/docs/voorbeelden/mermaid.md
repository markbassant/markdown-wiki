# Mermaid-voorbeelden

Een code-blok met taal `mermaid` wordt in de browser als diagram gerenderd, met het donker/licht thema van de wiki. Klik op **✏️ Bewerken** om de ruwe code te zien.

## Flowchart

```mermaid
graph TD
    A[Start] --> B{Keuze}
    B -->|ja| C[Doorgaan]
    B -->|nee| D[Stop]
    C --> E[Klaar]
```

## Sequence-diagram

```mermaid
sequenceDiagram
    participant B as Browser
    participant S as Server
    B->>S: GET /page/index.md
    S-->>S: wikimap live inlezen
    S-->>B: HTML met zijkbalk en pagina
```

## Gantt

```mermaid
gantt
    title Voorbeeldplanning
    section Fases
    Ontwerp      :a1, 2026-01-01, 7d
    Bouw         :a2, after a1, 14d
    Test         :a3, after a2, 5d
```

## Fallback

Kan de mermaid-bibliotheek niet laden (bijvoorbeeld omdat de server niet vanuit de projectmap is gestart), dan blijven de diagrammen als platte codeblokken staan. Een diagram met ongeldige syntaxis kan mermaid niet renderen en toont mermaids eigen foutmelding; schrijf je diagrammen dus met geldige syntaxis.

Zie [Functionaliteit](/page/docs/functionaliteit.md) voor de details.
