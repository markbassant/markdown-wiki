# Mermaid

Diagrammen schrijf je als code-blok met `mermaid` als taal. De browser rendert ze met de lokaal meegeleverde mermaid-bibliotheek.

## Flowchart

```mermaid
graph TD
    Start[Server start] --> Scan{Map scannen}
    Scan -->|index.md gevonden| Render[Startpagina renderen]
    Scan -->|geen index.md| Lijst[Paginalijst tonen]
    Render --> Klaar((Wiki))
    Lijst --> Klaar
```

## Diagram als documentatie

```mermaid
flowchart LR
    A[[Wiki-link]] --> B{Bestaat de pagina?}
    B -->|ja| C[Open pagina]
    B -->|nee| D[Rode link]
    D --> E[Editor: pagina aanmaken]
    E --> C
```

## Regels

- De inhoud van een mermaid-blok wordt niet als markdown of wiki-link geïnterpreteerd
- Het diagram volgt het donker/licht thema van de wiki
- Lukt het renderen niet, dan zie je de platte diagramcode als fallback
- De bibliotheek wordt door de server zelf geleverd (`assets/mermaid.min.js`, MIT-licentie): geen CDN of internet nodig

Zie ook [[markdown]].
