# Structuur

## Mappen zijn secties

- Een map **met** `index.md`: die pagina is de sectiepagina en wordt gerenderd in het hoofdscherm
- Een map **zonder** `index.md`: de map is een navigatiegroep; openen geeft een overzicht van de subpagina's, nooit een kale bestandslijst zoals op GitHub

## Voorbeeld

```text
mijn-wiki/
├── index.md          <- startpagina van de wiki
├── gidsen/
│   ├── index.md      <- sectiepagina van "gidsen"
│   └── installatie.md
└── referentie/
    ├── markdown.md
    └── wiki-links.md
```

## Breadcrumbs

Bovenaan elke pagina loopt een pad zoals `Wiki / gidsen / installatie`, klikbaar per map. Zie [[Markdown]] voor de ondersteunde syntax en [[wiki-links]] voor koppelingen tussen pagina's.
