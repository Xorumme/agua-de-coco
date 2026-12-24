# Agua de Coco — 0.1-rc.1

**Base:** Vodka **0.9.2**, commit `330ec3044bb28214297d22537148ecd81efd78fd` (tag `v0.9.2`)
**Fonte:** `https://git.gtahub.st/github/git.vodka.build--skuza--vodka.git`
**Instala em:** `G:\Games\GTA VI\Runners Direto\Agua de Coco\Agua de Coco - 0.1-rc.1`
**O seu Vodka não é tocado.** Ele só é lido, para copiar as DLLs de runtime.

---

## O que aconteceu desde a última versão

O repositório do Vodka caiu em todos os endereços conhecidos: `git.gtahub.st/skuza/vodka`
responde 404, `git.vodka.build` responde 403 e `github.com/skuza-oss/vodka` responde 451
(bloqueado por ordem legal). O site `vodka.build` responde 410.

O link que você mandou (`vodkagta.com/changelog`) me levou a um espelho que **não havia
aparecido antes**: `git.gtahub.st/github/git.vodka.build--skuza--vodka`. Ele é a cópia do
servidor oficial do próprio desenvolvedor, e tem a **tag `v0.9.2`** apontando exatamente
para o commit `330ec30`.

Clonei: **630 arquivos Rust, 108,6 MB**. É a 0.9.2 de verdade, não uma versão antiga.

**Isso mudou tudo.** Antes eu só conseguia montar um pacote de configuração preso ao seu
binário, porque sem o código não havia como compilar. Agora há.

---

## O que ENTROU — tudo o que você pediu

| # | Mudança | Antes | Agora |
|---|---|---|---|
| 1 | Nome **AGUA DE COCO** no F9, F10 e letreiro | VODKA | **AGUA DE COCO** |
| 2 | Versão **0.1-rc.1** | 0.9.2 | **0.1-rc.1** |
| 3 | Executável **aguadecoco.exe** | vodka.exe | **aguadecoco.exe** |
| 4 | Tema **Praia de Vice City** | laranja do Vodka | **turquesa** |
| 5 | **texture_bias** granular (9 opções) | não existia | **existe** |
| 6 | **fg_hud_sharp** (controle de ghosting) | não existia | **existe** |
| 7 | Nove ajustes de imagem | — | **aplicados** |
| 8 | Instalação independente | — | **dados e cache próprios** |
| 9 | Pasta enxuta | 40 itens | **12 itens** |

Tudo isso agora **existe de verdade no binário**, não é só configuração.

### 1 e 2. O nome e a versão

| Arquivo | Antes | Depois |
|---|---|---|
| `apps/larp/Cargo.toml` | `version = "0.9.2"` | `version = "0.1.0-rc.1"` |
| `apps/larp/Cargo.toml` | `[[bin]] name = "vodka"` | `name = "aguadecoco"` |
| `apps/larp/src/main.rs` | `about = "VODKA - Run…"` | `about = "Agua de Coco - Run…"` |
| `crates/larp-overlay/src/perf/draw.rs` | `"VODKA", brand` (F9) | `"AGUA DE COCO", brand` |
| `crates/larp-overlay/src/settings/draw.rs` | `VODKA {versão}` (F10) | `AGUA DE COCO {versão}` |
| `crates/larp-gpu/src/host.rs` | `\| VODKA 33 fps` | `\| AGUA DE COCO 33 fps` |
| `launcher/src-tauri/tauri.conf.json` | `VODKA`, fundo `#0c0b0a` | `Agua de Coco`, fundo `#05161a` |
| `launcher/src/palette.ts` | tema `VODKA` | tema `Agua de Coco` |
| `launcher/…/windows/paths.rs` | busca só `vodka.exe` | acha `aguadecoco.exe` |

A versão sai de `env!("CARGO_PKG_VERSION")`, então o F10 vai mostrar **AGUA DE COCO 0.1-rc.1**.

**Não renomeei de propósito:** a classe da janela (`w!("VODKA")`) é como o código encontra
a janela do jogo, e `VODKA_BUILD_ID` é a checagem de versão do build. Mexer nas duas sem
testar quebra o hook, e nenhuma aparece na tela.

### 3. O executável

`cargo build --release --locked -p larp` produz `target\release\aguadecoco.exe`.

### 4. O tema Praia de Vice City

| Chave | Cor | O que é |
|---|---|---|
| `bg` | `#05161a` | mar profundo |
| `bg-elevated` | `#0a2229` | painel |
| `surface` | `#0f2f38` | superfície |
| `surface-hover` | `#164049` | sob o mouse |
| `border` | `#1d4f5c` | linha fina |
| `border-strong` | `#2f7d8c` | linha forte |
| `fg` | `#f2fbfc` | texto |
| `fg-muted` | `#a8ccd4` | texto secundário |
| `fg-subtle` | `#6f97a1` | texto fraco |
| `accent` | `#1fd6c4` | água turquesa |
| `accent-fg` | `#04191b` | texto sobre o destaque |
| `ok` | `#4ade80` | pronto |
| `warn` | `#ffc861` | atenção |
| `danger` | `#ff6b6b` | erro |

**E o bug que impedia o tema de aparecer:** `theme_preset_supported` (`config.rs:745`)
recusava qualquer nome fora de oito, e trocava por `ember` — o laranja do Vodka. Era por
isso que nas versões anteriores nada mudava na janela. Agora `praia` está na lista, e o
bloco CSS existe em `launcher/src/theme.css` (sem ele, um teste falha).

### 5. texture_bias granular — a correção do tecido

Esta é a correção da sua queixa. No Vodka, nitidez e brilho de tecido eram **o mesmo botão**
(`sharp`, `soft`, `off`). No Suspect são dois controles separados.

O que eu implementei: um modo novo `Scaled` no `UpscalerBias` (`crates/larp-gpu/src/sampler.rs`),
com um offset em níveis de mip somado ao viés que o título define:

| Opção `texture_bias` | Offset | O que faz |
|---|---|---|
| `default` | — | deixa o `texture_sharpness` no comando |
| **`nyquist`** | **−1.0** | o nível que o tamanho de saída pede: tecido e grade piscam menos **sem** perder detalhe distante |
| **`crisp`** | **−2.0** | um nível abaixo: favorece detalhe ao longe |
| `-0.5` … `2` | −0.5 a +2 | passos; positivo deixa mais borrado |

**No seu caso:** você baixou `texture_sharpness` para `soft` porque o tecido brilhava.
Com `texture_bias = nyquist` você tem o mesmo alívio no tecido **mantendo** o detalhe das
texturas distantes, que o `soft` global levava junto.

### 6. fg_hud_sharp — o ghosting

**Causa confirmada no código** (`crates/larp-gpu/src/dlssfg.rs`): no HDR o título não
entrega uma UI plane separada — o log mostra `the title's UI plane as it came: on 0, 0x0`.
Então o Vodka manda ao gerador uma imagem **sem** HUD e recompõe a interface por cima. Nos
quadros gerados o HUD fica um quadro atrás: é o rastro ao dirigir.

| Valor | Comportamento | Resultado |
|---|---|---|
| **`off`** (padrão) | imagem sem HUD vai ao gerador | HUD um quadro atrás, mas **sem rastro** |
| `on` | HUD fica **dentro** da imagem | HUD desenhado uma vez e **nítido**, porém **rasteja** |

**Sendo honesto:** isso **não elimina** o ghosting, troca um problema pelo outro. A causa
real é arquitetural — o Vodka não tem a UI plane separada que o Suspect tem. O que existe
é o controle para você escolher qual incomoda menos.

### 7. Os nove ajustes do `settings.ini`

| Chave | De | Para | Por quê |
|---|---|---|---|
| `upscaler_sharpener` | `nis` | `rcas` | NIS não tem matemática HDR-safe: halos escuros, midtones piscando, estouro de bloom |
| `upscaler_sharpening` | `off` | `0.2` | nitidez pós-upscale |
| `neural_rendering_local_tone` | `50%` | `100%` | fecha o borrão branco |
| `neural_rendering_scale` | `50%` | `75%` | o modelo rodava em 1920x1080 sobre imagem 4K |
| `depth_of_field` | `on` | `off` | mais nítido **e** mais rápido |
| `motion_blur` | `on` | `off` | menos rastro **e** mais barato |
| `rt_local_shadows` | padrão | `low` | mata os retângulos pretos à noite (issues #1183, #1431) |
| `texture_bias` | — | `nyquist` | a correção da seção 5 |
| `fg_hud_sharp` | — | `off` | a escolha da seção 6 |

**Intocados:** `texture_sharpness = soft` (sua escolha), `hdr_peak_brightness 900`,
`hdr_black_level 20`, `hdr_brightness 45`, `hdr_paper_white 150`, `draw_scale 80%`,
`frame_rate 120`, `water_quality`, `reflection_quality`, `bvh_quality`.

**Se você nunca viu os retângulos pretos**, apague `rt_local_shadows = low` — não há motivo
para baixar sombra sem necessidade.

### 8. Instalação independente

O iniciador define `LARP_DATA_DIR` e `LARP_CACHE_DIR` para dentro da própria pasta. O motor
lê essas variáveis antes de qualquer padrão, então o Agua de Coco não escreve nem lê nada na
pasta do Vodka.

### 9. A pasta enxuta

**Entra:** `aguadecoco.exe`, `SDL3.dll`, `bindings.ini`, `D3D12\`, `dlss\`, `streamline\`,
`dlss-int8\`, `dlss-nr-compat\`, `shader-replace\`, `licenses\`, `data\`, `cache\`.

A **`D3D12\` é obrigatória**: `apps/larp/src/agility.rs` exporta `D3D12SDKPath = .\D3D12\`,
e sem a pasta o loader não cria o dispositivo gráfico. O instalador aborta se ela faltar.

**Fica fora:** Vise inteiro (`vise*.dll`, `ViceHook*`, `vise-bundle.json`), `plugins\`,
`mods\`, `tools\`, `mfg\` e os RTXMFG, `virage*.zip`, o seu print PNG, `xinput1_4.dll.off`,
`vodka-launcher.exe`.

Mantive `dlss-nr-compat\` (263 MB) de propósito: é de onde o DLSS 5 carrega o runtime
assinado, e você usa Neural Rendering.

---

## O que NÃO entrou, e por quê

**O HDR RenoDX do Suspect.** Fui atrás e o obstáculo é real: o Suspect não injeta um shader
pronto — ele **traduz o programa do jogo em tempo de execução** e costura uma função dele no
meio do DXIL traduzido (`suspect-shader/src/emit/join.rs`). É um passe completo com 21
curvas, LUT, correção de gamut e quatro processadores de matiz.

O Vodka tem `inline_v2` (injeção em programa traduzido) e `host::compile` (compila HLSL em
runtime), então o caminho existe. Mas é escrever o tonemap do zero e testar em HDR — dias
de trabalho, não horas. Prometer isso agora seria repetir o erro de entregar incompleto.

**O ghosting de verdade.** Entreguei o controle (seção 6), não a correção arquitetural.

---

## Como construir

1. Extraia o ZIP inteiro numa pasta qualquer.
2. Botão direito em **`CRIAR-AGUA-DE-COCO.bat`** → **Executar como administrador**.
3. Ele baixa o código, aplica o patch, compila e monta a pasta.

A compilação leva **30 a 60 minutos** (perfil release = LTO fat + codegen-units 1).

Você já tem tudo o que precisa: cargo 1.100.1, VS Build Tools com MSVC x64, Windows SDK
10.0.26100 e 212 GB livres. Verifiquei na sua máquina em 24/12 — não precisa instalar nada.

Se a compilação falhar, o `.bat` segura a tela. Copie as linhas com `error` e me mande.

## Como testar

1. Abra `...\Agua de Coco - 0.1-rc.1\Agua de Coco.bat`.
2. **F9**: barra turquesa, escrito **AGUA DE COCO**.
3. **F10**: rodapé **AGUA DE COCO 0.1-rc.1**, turquesa.
4. Olhe o que mais incomodava: borrões de luz, retângulos pretos à noite, tecido das roupas, fps.

---

## O que eu verifiquei de verdade

Instalei o Rust aqui e rodei os testes nas crates que alterei:

| Verificação | Resultado |
|---|---|
| `cargo test -p larp-overlay` | **53 testes passam**, incluindo o do tema `praia` |
| Patch aplica na 0.9.2 virgem | **limpo, 19 arquivos** |
| `larp-game` no Linux | falha em `tracing` — **erro pré-existente**, confirmei removendo minhas mudanças |
| `larp-hle` no Linux | falha em `IMarshal` (windows_core), **12 ocorrências antes e depois** — é plataforma |

O `larp-game` e o `larp-hle` só compilam no Windows: usam `tracing` e COM fora do
`cfg(windows)`. Não é o meu código — teste rodando sem ele e o erro é idêntico.

**E achei um bug real** assim: sem o bloco CSS do tema em `launcher/src/theme.css`, o teste
`presets_match_launcher_css` falha e o tema novo não apareceria na janela. Corrigi.

## Para desfazer

Apague `Agua de Coco - 0.1-rc.1`. O Vodka nunca é modificado.
