# Installatie

## Bouwen

```bash
cargo build --release
```

## Draaien

```bash
./target/release/markdown-wiki <pad-naar-wiki-map> --port 3000
```

Open daarna `http://localhost:3000` in je browser. Start de server vanuit de projectmap, zodat `assets/mermaid.min.js` gevonden wordt.

## Eisen

- Een map met `.md`-bestanden (`.markdown` werkt ook)
- Optioneel per map een `index.md` als sectiepagina
- Git is optioneel: is de map een git-repo, dan toont de server de branch, de laatste commit en per pagina de laatste wijziging

De server draait volledig lokaal op `127.0.0.1` en leest de map bij elk verzoek opnieuw in, dus wijzigingen zie je direct. Zie ook [[Structuur]] voor hoe de mappen worden gepresenteerd.
