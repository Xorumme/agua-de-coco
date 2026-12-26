# Tema Agua de Coco

O motor lê o tema de `LARP_OVERLAY_THEME`, no formato:

```
preset=nome;chave=hex;chave=hex;...
```

Cada chave sobrescreve o preset. Chave inválida é ignorada em silêncio.
Não é preciso recompilar para trocar de tema.

## Paleta

| Chave | Cor | O que pinta |
|---|---|---|
| `bg` | `#101d30` | fundo, céu da noite |
| `bg-elevated` | `#182a42` | painel elevado |
| `surface` | `#22395a` | superfície de controles |
| `surface-hover` | `#2c486f` | superfície sob o cursor |
| `border` | `#41587a` | linha fina |
| `border-strong` | `#6d83a3` | linha de destaque |
| `fg` | `#fbeeda` | texto principal |
| `fg-muted` | `#c3bcb4` | texto secundário |
| `fg-subtle` | `#93949d` | texto fraco |
| `accent` | `#ff7d9a` | rosa neon (destaque) |
| `accent-fg` | `#2b0714` | texto sobre o destaque |
| `ok` | `#5fd6c3` | estado bom |
| `warn` | `#f5b95a` | atenção |
| `danger` | `#ff7a7a` | erro |

## Linha pronta

Para o Windows (arquivo `.bat`, sem quebras de linha):

```bat
set "LARP_OVERLAY_THEME=preset=praia;bg=101d30;bg-elevated=182a42;surface=22395a;surface-hover=2c486f;border=41587a;border-strong=6d83a3;fg=fbeeda;fg-muted=c3bcb4;fg-subtle=93949d;accent=ff7d9a;accent-fg=2b0714;ok=5fd6c3;warn=f5b95a;danger=ff7a7a"
```

O `preset=praia` serve apenas de base: todas as 14 cores são sobrescritas em
seguida, então a paleta final é a do Agua de Coco.

## Outros presets

O código traz `ember`, `obsidian`, `paper`, `vice`, `ocean`, `leonida`, `zinc`,
`chalk`, `ink`, `praia` (o do Agua de Coco) e `postal` (claro). Usar só o nome aplica a paleta inteira:

```
set "LARP_OVERLAY_THEME=vice"
```

## Launcher ou `.bat`

- **Pelo launcher:** vale o tema escolhido no próprio launcher, que substitui a variável.
- **Pelo `Agua de Coco.bat`:** vale a variável definida no arquivo.
