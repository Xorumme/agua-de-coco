# Tema Praia de Vice City

O motor lê o tema de `LARP_OVERLAY_THEME`, no formato:

```
preset=nome;chave=hex;chave=hex;...
```

Cada chave sobrescreve o preset. Chave inválida é ignorada em silêncio.
Funciona em binário compilado sem mudança de código — não precisa recompilar
para trocar de tema.

## Paleta

| Chave | Cor | O que pinta |
|---|---|---|
| `bg` | `#05161a` | fundo, mar profundo |
| `bg-elevated` | `#0a2229` | painel elevado |
| `surface` | `#0f2f38` | superfície de controles |
| `surface-hover` | `#164049` | superfície sob o cursor |
| `border` | `#1d4f5c` | linha fina |
| `border-strong` | `#2f7d8c` | linha de destaque |
| `fg` | `#f2fbfc` | texto principal |
| `fg-muted` | `#a8ccd4` | texto secundário |
| `fg-subtle` | `#6f97a1` | texto fraco |
| `accent` | `#1fd6c4` | água turquesa (destaque) |
| `accent-fg` | `#04191b` | texto sobre o destaque |
| `ok` | `#4ade80` | estado bom |
| `warn` | `#ffc861` | atenção |
| `danger` | `#ff6b6b` | erro |

## Linha pronta

Para o Windows (arquivo `.bat`, sem quebras de linha):

```bat
set "LARP_OVERLAY_THEME=preset=ocean;bg=05161a;bg-elevated=0a2229;surface=0f2f38;surface-hover=164049;border=1d4f5c;border-strong=2f7d8c;fg=f2fbfc;fg-muted=a8ccd4;fg-subtle=6f97a1;accent=1fd6c4;accent-fg=04191b;ok=4ade80;warn=ffc861;danger=ff6b6b"
```

O `preset=ocean` serve apenas de base: todas as 14 cores são sobrescritas em
seguida, então a paleta final é a Praia.

## Outros presets

O código traz `ember`, `obsidian`, `paper`, `vice`, `ocean`, `leonida`, `zinc`,
`chalk`, `ink` e `praia`. Usar só o nome aplica a paleta inteira:

```
set "LARP_OVERLAY_THEME=vice"
```

## Cuidado com o launcher

Se o jogo for aberto pelo `vodka-launcher.exe`, o launcher **sobrescreve**
`LARP_OVERLAY_THEME` com o tema do próprio `launcher-config.json`
(`process/environment.rs`). Nesse caso o tema tem de ser escolhido no launcher,
não na variável.

O `Agua de Coco.bat` roda o motor direto, sem launcher, e por isso respeita a
variável.
