# Markdown-voorbeelden

De server rendert GitHub-flavored markdown. De belangrijkste elementen, met de ruwe code er via ✏️ Bewerken naast.

## Koppen, tekst en lijsten

Koppen in drie niveaus:

```markdown
# Kop 1 (gebruik per pagina bij voorkeur één)
## Kop 2
### Kop 3
```

Tekst kan **vet**, *cursief*, ~~doorgestreept~~ en `inline code` bevatten.

- Ongeordende lijst
- Tweede punt
  - Genest punt
- Derde punt

1. Geordende lijst
2. Tweede punt

## Taaklijstje

- [x] Server bouwen
- [x] Wiki-links toevoegen
- [ ] Export als statische site (open idee)

## Tabel

| Optie | Betekenis |
| --- | --- |
| `--port` | poort |
| `--branch` | branch bij klonen |
| `--refresh` | pull-interval |

## Quote

> De server leest bij elk verzoek opnieuw in: aanpassingen zijn direct zichtbaar.

## Code

Inline: `std::net::TcpListener`. Blok:

```rust
let listener = TcpListener::bind(("127.0.0.1", port))?;
```

## Horizontale lijn

---

Zie [Functionaliteit](/page/docs/functionaliteit.md) voor alle onderdelen.
