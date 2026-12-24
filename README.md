# Agua de Coco

Camada de compatibilidade para Windows x64 que roda o título a partir de uma cópia
que você fornece. Partimos do **Vodka 0.9.2** e seguimos com identidade e ajustes
próprios, focados em um setup específico: **Ryzen 7 7800X3D + RTX 5080 + 4K HDR**.

> **Aviso:** projeto não oficial. Não tem relação com a Rockstar Games ou a
> Take-Two Interactive, não distribui arquivos do jogo e requer uma cópia legítima
> de sua propriedade. **Este repositório não contém nenhum arquivo, código ou
> asset do jogo.**

---

## Origem e crédito

Este projeto parte do **Vodka 0.9.2** (commit `330ec30`, tag `v0.9.2`), de
**skuza** e contribuidores, sob **GPL-3.0-or-later**. O Vodka, por sua vez, é um
fork do **larp**, a camada original da qual os ports de Xbox Series derivam.

Todo o mérito pela base é deles. A partir do commit acima o projeto segue por
conta própria: **não depende do repositório de origem para compilar**.

O README original está preservado em [`docs/VODKA-README.md`](docs/VODKA-README.md)
e o histórico de mudanças da base em [`docs/VODKA-CHANGELOG.md`](docs/VODKA-CHANGELOG.md).

## O que muda nesta versão

### Identidade

| Item | Vodka | Agua de Coco |
|---|---|---|
| Executável | `vodka.exe` | `aguadecoco.exe` |
| Versão | `0.9.2` | `0.1.0-rc.1` |
| Painel (F9) | `VODKA` | `AGUA DE COCO` |
| Menu (F10) | `VODKA 0.9.2` | `AGUA DE COCO 0.1-rc.1` |
| Tema | laranja `ember` | turquesa `praia` |

O tema **Praia de Vice City** é o preset `praia`: mar profundo, turquesa e areia
molhada. Ele também pode ser aplicado por variável de ambiente, sem recompilar —
veja [`docs/tema.md`](docs/tema.md).

### `texture_bias` — nitidez sem brilho no tecido

Na base, nitidez de textura e brilho de tecido eram o **mesmo botão**
(`texture_sharpness`: `sharp`, `soft`, `off`). Quem baixava para `soft` porque o
tecido brilhava perdia junto o detalhe das texturas distantes.

Aqui são dois controles. `texture_bias` aplica um offset em níveis de mip somado
ao viés que o título define, em nove passos:

| Valor | Offset | Efeito |
|---|---|---|
| `default` | — | deixa `texture_sharpness` no comando |
| `nyquist` | −1.0 | o nível que o tamanho de saída pede: menos cintilação em tecido e grade, **sem** perder detalhe distante |
| `crisp` | −2.0 | um nível abaixo: favorece detalhe ao longe |
| `-0.5` … `2` | −0.5 a +2 | passos; positivo é mais borrado |

Aceita também por ambiente: `LARP_TEXTURE_BIAS=nyquist`.

### `fg_hud_sharp` — o rastro do HUD

No HDR o título não entrega uma *UI plane* separada, então o HUD entra na imagem
que vai ao gerador de quadros e aparece um quadro atrás.

| Valor | Efeito |
|---|---|
| `off` (padrão) | HUD um quadro atrás, mas **sem rastro** |
| `on` | HUD desenhado uma vez e nítido, porém **rasteja** ao mover a câmera |

**Não elimina o ghosting** — troca um problema pelo outro. A correção real exige
separar a UI plane no HDR, o que ainda não está feito.

### Perfil de imagem

O `settings.ini` que acompanha o projeto vem com estes ajustes. Cada um tem fonte
documentada no [`PATCH-NOTES.md`](PATCH-NOTES.md):

| Chave | Valor | Por quê |
|---|---|---|
| `upscaler_sharpener` | `rcas` | o NIS não tem matemática segura em HDR: halos escuros e estouro de bloom |
| `upscaler_sharpening` | `0.2` | nitidez depois do upscale |
| `neural_rendering_scale` | `75%` | abaixo disso o modelo do DLSS 5 roda em meia resolução e borra |
| `neural_rendering_local_tone` | `100%` | fecha o borrão branco em áreas claras |
| `depth_of_field` | `off` | mais nítido **e** mais rápido |
| `motion_blur` | `off` | menos rastro **e** mais barato |
| `rt_local_shadows` | `low` | evita retângulos pretos à noite sob luz de poste |
| `texture_bias` | `nyquist` | a correção do tecido |
| `fg_hud_sharp` | `off` | mantém o HUD sem rastro |

---

## Requisitos

**Do jogo:** uma cópia sua de GTA VI para Xbox Series. Nada é incluído aqui.

**Para compilar:**

| Item | Necessário para |
|---|---|
| Rust (versão fixada em `rust-toolchain.toml`) | todo o projeto |
| Visual Studio Build Tools com MSVC x64 | `opus` e `libdeflate` são C |
| Windows SDK com `dxc.exe` | shaders |

**Para rodar**, na pasta do executável: as DLLs de runtime — D3D12 (Agility SDK),
DLSS, Streamline, FidelityFX, XeSS e SDL3. O script `scripts/get-runtimes.ps1`
baixa todas dos servidores dos próprios fabricantes (Microsoft, NVIDIA, Intel, AMD).

## Compilar

```
cargo build --release --locked -p larp
```

Saída: `target\x86_64-pc-windows-msvc\release\aguadecoco.exe`

A primeira compilação leva de **30 a 60 minutos**: o perfil release usa
`lto = "fat"` e `codegen-units = 1`.

## Rodar

```
aguadecoco.exe run "<pasta do jogo>\game_scarlett_master.exe" --execute
```

O subcomando `run` é **obrigatório** — sem ele o motor não inicia o jogo.

### Atalho

O `Agua de Coco.bat` (no `PATCH-NOTES.md`) faz isso por você: pergunta o caminho
do jogo na primeira vez, guarda em `jogo.txt` e define as variáveis de dados.

---

## Variáveis de ambiente

| Variável | Efeito |
|---|---|
| `LARP_DATA_DIR` | onde ficam as configurações e os dados do título |
| `LARP_CACHE_DIR` | onde fica o cache de shaders (seguro apagar) |
| `LARP_OVERLAY_THEME` | tema do overlay: `preset=nome;chave=hex;...` |
| `LARP_RESOLUTION` | resolução, aplicada no start |
| `LARP_HDR` | `1`/`0` força HDR ligado ou desligado |
| `LARP_TEXTURE_BIAS` | mesmo que a opção `texture_bias` |
| `LARP_FG_HUDLESS` | mesmo que a opção `fg_hud_sharp` |
| `LARP_MIP_BIAS` | `auto`, `auto-soft` ou um número |
| `LARP_SECONDARY_MIP_BIAS` | `sharp`, `soft` ou `off` |

O motor lê `LARP_DATA_DIR` e `LARP_CACHE_DIR` antes de qualquer padrão — por isso
duas instalações podem conviver na mesma máquina sem se atrapalhar.

## Opções do menu (F10)

As opções ficam em `%LARP_DATA_DIR%\<hash da build>\settings.ini`, ou na pasta
`data\` ao lado do executável. O F10 mostra as mesmas opções e grava cada mudança
no arquivo na hora.

Chave desconhecida é ignorada e anotada no log — nada quebra.

---

## O que ainda não está feito

Sendo explícito, para ninguém esperar o que não existe:

- **HDR com tone mapping próprio.** A base só apresenta PQ e oferece quatro
  sliders (peak, black, brightness, paper white). Um tonemap completo exige
  reescrever o shunt de cor, o que é trabalho de dias.
- **Correção do ghosting.** O `fg_hud_sharp` dá o controle, não a solução: a
  correção arquitetural é separar a *UI plane* no HDR.
- **Renomear a identidade interna.** A classe da janela (`VODKA`) e o carimbo
  `VODKA_BUILD_ID` continuam com o nome antigo de propósito: são como o código
  encontra a janela e confere a versão. Mexer neles sem testar quebra o hook, e
  nenhum dos dois aparece na tela.

## Licença

**GPL-3.0-or-later**, a mesma da base. Se este projeto for distribuído, o código
correspondente precisa ser publicado sob a mesma licença.

As bibliotecas de terceiros mantêm suas próprias licenças — veja `licenses/` e
`third-party/`.

## Contribuir

O projeto nasceu focado em um setup. Se você tem hardware parecido e encontrou um
problema, um log ajuda mais que uma descrição: o motor registra decisões de
renderização, uso de VRAM e cada hitch.
