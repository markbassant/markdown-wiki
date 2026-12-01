# Installatie

## Bouwen

```bash
cargo build --release
```

## Starten

Met een expliciete map:

```bash
./target/release/markdown-wiki <pad-naar-wiki-map> --port 3000
```

Zonder pad-argument serveert de server standaard de map `repos/` naast de opstartmap:

```bash
./target/release/markdown-wiki --port 3000
```

Start de server vanuit de projectmap, zodat `assets/` gevonden wordt.

## Git-repo als bron

In plaats van een map kun je een git-URL opgeven:

```bash
./target/release/markdown-wiki https://github.com/gebruiker/wiki-repo.git --port 3000
```

- De repo wordt shallow gekloond naar `repos/<naam-uit-url>` naast de opstartmap
- Bestaat de kloon al, dan wordt bij de start `git pull --ff-only` gedaan; faalt dat, dan wordt de bestaande kloon gewoon geserveerd
- Opties: `--branch <naam>` en `--refresh <sec>` (periodiek pullen terwijl de server draait)

## Opties

| Optie | Betekenis |
| --- | --- |
| `<pad>` of `<git-url>` | wiki-map of te klonen repo; zonder deze optie is `repos/` de root |
| `--port <nr>` | poort (standaard 3000) |
| `--branch <naam>` | branch bij het klonen van een repo |
| `--refresh <sec>` | interval voor periodiek pullen |

## Eisen

- Een map met `.md`-bestanden (`.markdown` werkt ook)
- Git is optioneel
- De server draait volledig lokaal op `127.0.0.1` en leest de map bij elk verzoek opnieuw in

Zie ook [Architectuur](/page/docs/architectuur.md).
