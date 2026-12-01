# Wiki-link-voorbeelden

Wiki-links koppelen pagina's op bestandsnaam, zonder extensie. De ruwe vormen (via ✏️ Bewerken):

## Op naam

`[[mermaid]]` wordt: [[mermaid]]

## Met label

`[[mermaid|het mermaid-voorbeeld]]` wordt: [[mermaid|het mermaid-voorbeeld]]

## Met map

`[[voorbeelden/markdown]]` wordt: [[voorbeelden/markdown]]

Met map én label: `[[voorbeelden/mermaid|het diagramvoorbeeld]]` wordt: [[voorbeelden/mermaid|het diagramvoorbeeld]]

## Ontbrekende pagina

Een link naar een pagina die niet bestaat is rood en klikbaar; de editor opent om de pagina aan te maken:

[[deze-pagina-bestaat-nog-niet]]

## In code blijft het letterlijk

Binnen een codeblok of inline code wordt een wiki-link niet omgezet:

```
[[deze-blijft-letterlijk]]
```

Zie [Functionaliteit](/page/docs/functionaliteit.md) voor de details.
