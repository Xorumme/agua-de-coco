# Agua de Coco

Port independente das configurações e do motor, focado em um setup específico:
**Ryzen 7 7800X3D + RTX 5080 + 32 GB DDR5 + Alienware AW3225QF (4K HDR 240 Hz)**.
Sem álcool, como o nome diz.

> **Origem:** este projeto parte do **Vodka 0.9.2** (commit `330ec30`, tag `v0.9.2`),
> de skuza e contribuidores, sob **GPL-3.0-or-later**. Todo o crédito pela base é deles.
> A partir daqui seguimos sozinhos: o projeto não depende do repositório de origem para compilar.

---

## O que é diferente nesta versão (0.1-rc.1)

| # | Mudança | Efeito |
|---|---|---|
| 1 | Nome **Agua de Coco**, versão `0.1-rc.1`, binário `aguadecoco.exe` | identidade própria |
| 2 | Tema **Praia de Vice City** | turquesa no lugar do laranja |
| 3 | `texture_bias` — viés de textura em 9 passos | nitidez sem o brilho no tecido |
| 4 | `fg_hud_sharp` | escolha entre HUD nítido com rastro ou sem rastro |
| 5 | Perfil de imagem ajustado | menos borrão, mais nitidez, sem perder fps |

### `texture_bias`

No Vodka, nitidez de textura e brilho de tecido eram o **mesmo botão**. Aqui são
dois controles: um offset em níveis de mip somado ao viés que o título define.

| Valor | Offset | O que faz |
|---|---|---|
| `default` | — | deixa `texture_sharpness` no comando |
| `nyquist` | −1.0 | o nível que o tamanho de saída pede: tecido e grade piscam menos **sem** perder detalhe distante |
| `crisp` | −2.0 | um nível abaixo: favorece detalhe ao longe |
| `-0.5` … `2` | −0.5 a +2 | passos; positivo é mais borrado |

### `fg_hud_sharp`

No HDR o título não entrega uma UI plane separada, então o HUD entra na imagem
que vai ao gerador de quadros e fica um quadro atrás.

| Valor | Efeito |
|---|---|
| `off` (padrão) | HUD um quadro atrás, mas **sem rastro** |
| `on` | HUD nítido, porém **rasteja** ao mover a câmera |

Não elimina o ghosting — troca um problema pelo outro. A correção real exige
separar a UI plane no HDR.

### Perfil de imagem

| Chave | Valor | Por quê |
|---|---|---|
| `upscaler_sharpener` | `rcas` | NIS não tem matemática HDR-safe: halos escuros e estouro de bloom |
| `upscaler_sharpening` | `0.2` | nitidez depois do upscale |
| `neural_rendering_scale` | `75%` | abaixo disso o modelo roda em meia resolução e borra |
| `neural_rendering_local_tone` | `100%` | fecha o borrão branco do DLSS 5 |
| `depth_of_field` | `off` | mais nítido e mais rápido |
| `motion_blur` | `off` | menos rastro e mais barato |
| `rt_local_shadows` | `low` | evita retângulos pretos à noite em luz de poste |

---

## Requisitos

Do jogo: uma cópia sua de GTA VI para Xbox Series. **Este repositório não contém
nenhum arquivo do jogo** — nem código, nem assets, nem builds.

Para compilar:

- **Rust** (o `rust-toolchain.toml` fixa a versão)
- **Visual Studio Build Tools** com MSVC x64 (o `opus` e o `libdeflate` são C)
- **Windows SDK** com `dxc.exe`

Para rodar: as DLLs de runtime na pasta do executável — D3D12 (Agility SDK),
DLSS, Streamline, FidelityFX, XeSS e SDL3. O script `scripts/get-runtimes.ps1`
baixa todas dos servidores dos próprios fabricantes.

## Compilar

```
cargo build --release --locked -p larp
```

Sai em `target\x86_64-pc-windows-msvc\release\aguadecoco.exe`.

A primeira compilação leva de 30 a 60 minutos: o perfil release usa LTO fat e
`codegen-units = 1`.

## Rodar

```
aguadecoco.exe run "<pasta do jogo>\game_scarlett_master.exe" --execute
```

O subcomando `run` é obrigatório. Variáveis de ambiente úteis:

| Variável | Efeito |
|---|---|
| `LARP_DATA_DIR` | onde ficam as configurações e os dados do título |
| `LARP_CACHE_DIR` | onde fica o cache de shaders (pode ser apagado) |
| `LARP_OVERLAY_THEME` | tema do overlay: `preset=nome;chave=hex;...` |
| `LARP_RESOLUTION` | resolução, aplicada no start |

## Licença

**GPL-3.0-or-later**, a mesma da base. Se este projeto for distribuído, o código
correspondente precisa ser publicado sob a mesma licença.

## Créditos

- **skuza e contribuidores** — pelo Vodka, a base deste projeto
- **larpcity** — pelo `larp`, a camada de compatibilidade original
- Todos os autores das bibliotecas de terceiros em `third-party/` e `licenses/`

## Aviso

Projeto não oficial, sem relação com a Rockstar Games ou a Take-Two Interactive.
Não distribui nem incentiva a distribuição de arquivos do jogo. Requer uma cópia
legítima fornecida pelo usuário.
