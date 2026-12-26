# Guia técnico

Como instalar, ajustar, medir e compilar o Agua de Coco.

Este guia acompanha a **0.1.0**.

**Nesta página:** [Requisitos](#requisitos) · [Instalar e abrir](#instalar-e-abrir) · [Pastas](#o-que-há-em-cada-pasta) · [Ajustes](#ajustes) · [Medir](#medir-o-desempenho) · [Problemas](#se-algo-der-errado) · [Compilar](#compilar)

## Requisitos

| Item | Necessário |
|---|---|
| Sistema | Windows 11 de 64 bits |
| Placa de vídeo | NVIDIA RTX |
| Processador | Com suporte a AVX2 |
| Jogo | A sua própria cópia, na versão de Xbox Series |

O projeto é testado em um único PC, com RTX 5080 e Ryzen 7 7800X3D. Outras combinações podem se comportar de outro jeito.

## Instalar e abrir

1. Extraia o pacote em uma pasta só dele.
2. Abra o `launcher-agua-de-coco.exe` e informe onde está o `game_scarlett_master.exe`.
3. Deixe o launcher instalar os componentes que faltam. Entre eles estão os arquivos do DLSS, que a licença da NVIDIA não permite incluir no pacote.
4. Clique em **Jogar**.

Depois disso, o jogo também abre direto pelo `Agua de Coco.bat`.

A primeira abertura demora mais, porque o jogo prepara os shaders para a sua placa. Nas seguintes, esse trabalho já está guardado.

Quem prefere a linha de comando pode usar:

```
aguadecoco.exe run "<pasta do jogo>\game_scarlett_master.exe" --execute
```

### Atualizar

O launcher avisa quando sai uma versão nova e instala com um clique, depois de conferir o arquivo. Em **Configurações > Versão do Agua de Coco**, escolha entre receber só as versões estáveis ou também as de teste (RC). Configurações, saves e shaders são mantidos.

## O que há em cada pasta

| Local | Conteúdo |
|---|---|
| `data` | Configurações e saves. **Faça cópia desta pasta.** |
| `cache` | Shaders já preparados. Se for apagada, tudo é preparado de novo |
| `logs` | Registro das sessões abertas pelo `.bat` |
| `jogo.txt` | Endereço do jogo usado pelo `.bat` |

As configurações ficam em `data\<código do jogo>\settings.ini`.

## Ajustes

O caminho mais simples é o menu **F10**, dentro do jogo, ou o launcher. Os dois alteram o mesmo `settings.ini`. Alguns ajustes só valem na próxima abertura, e o menu avisa quando for o caso.

### Ponto de partida para 4K com HDR

É a base usada no desenvolvimento, com DLSS em Qualidade e ray tracing ligado:

| Opção | Valor | Por quê |
|---|---|---|
| `upscaler_mode` | `quality` | Gera a imagem em 1440p e amplia para 4K |
| `upscaler_sharpener` | `rcas` | Nitidez sem contornos escuros no HDR |
| `upscaler_sharpening` | `0.2` | Realce leve, sem exagero |
| `motion_blur` | `off` | Imagem limpa em movimento |
| `depth_of_field` | `off` | Fundo nítido |
| `rt_local_shadows` | `low` | Evita retângulos pretos perto de postes, à noite |

Com DLSS 5 ligado:

| Opção | Valor | Por quê |
|---|---|---|
| `neural_rendering_scale` | `75%` | Equilíbrio entre definição e peso |
| `neural_rendering_local_tone` | `100%` | Reduz o borrão branco nas áreas claras |

### Nitidez das texturas

`texture_bias` controla a nitidez das texturas em passos finos. Fica só no `settings.ini`, na seção `[picture]`.

| Valor | Resultado |
|---|---|
| `default` | Segue a opção `texture_sharpness` |
| `nyquist` | Bom detalhe ao longe, com menos cintilação em tecidos e grades |
| `crisp` | Mais nítido que `nyquist`, com mais risco de cintilação |
| `-0.5` a `2` | Ajuste manual, de meio em meio ponto. Quanto maior, mais suave |

### HUD com geração de quadros

`fg_hud_sharp` escolhe qual efeito incomoda menos:

| Valor | Resultado |
|---|---|
| `off` | HUD sem rastro, um quadro atrás da imagem. É o padrão |
| `on` | HUD nítido, com rastro ao mover a câmera |

### Conquistas

Ficam guardadas em `achievements.json`, junto das configurações, e funcionam sem internet.

| Opção | Valores | Resultado |
|---|---|---|
| `achievements` | `on`, `silent`, `off` | Aviso com som, só guardar ou desligar |
| `achievement_volume` | `0%` a `100%` | Volume do aviso |

Para usar outro som, coloque um arquivo WAV chamado `achievement-sound.wav` na pasta `data`. Para ver também o progresso em 25%, 50% e 75%, defina `LARP_ACHIEVEMENT_PROGRESS=1`.

### Variáveis de ambiente

São opcionais. Servem para testar algo sem mudar as suas configurações, e valem mais que o `settings.ini`.

| Variável | Para que serve |
|---|---|
| `LARP_DATA_DIR` | Trocar a pasta de configurações e saves |
| `LARP_CACHE_DIR` | Trocar a pasta dos shaders |
| `LARP_LOG_FILE` | Escolher o arquivo de registro |
| `LARP_RESOLUTION` | Definir a resolução de saída |
| `LARP_HDR` | Ligar (`1`) ou desligar (`0`) o HDR |
| `LARP_TEXTURE_BIAS` | O mesmo que `texture_bias` |
| `LARP_OVERLAY_THEME` | Mudar as [cores do menu F10](tema.md) |

O `Agua de Coco.bat` já define as pastas, o registro e o tema.

## Medir o desempenho

- **Benchmark do launcher:** repete o mesmo percurso, para comparar configurações em condições iguais.
- **`Medir a placa.bat`:** mostra o custo de cada etapa da imagem. Fique uns dois minutos em um lugar pesado, saia do jogo e abra `logs\medicao.log`. O jogo fica mais lento durante a medição.

Para comparar dois resultados, mantenha a mesma resolução, o mesmo HDR e a geração de quadros desligada. Feche o que estiver aberto em segundo plano.

## Se algo der errado

| Sintoma | O que tentar |
|---|---|
| HDR não liga | Ative o HDR nas configurações de tela do Windows antes de abrir o jogo |
| DLSS 5 não liga | Se o jogo foi encerrado à força, feche pelo menu e abra outra vez |
| DLSS não aparece | Abra o launcher e instale os componentes que ele indicar |
| O jogo não é encontrado | Apague o `jogo.txt` e abra o `.bat` de novo |

Se o problema continuar, [abra um relato](https://github.com/Xorumme/agua-de-coco/issues) com o seu PC, o ponto do jogo e o registro da pasta `logs`. Antes de enviar o registro, veja se ele não mostra nomes de pastas que você prefere manter privados.

## Compilar

Você precisa de:

- **Rust**, na versão indicada em `rust-toolchain.toml`;
- **Visual Studio Build Tools**, com o compilador C++ para x64;
- **Windows SDK**, que inclui o `dxc.exe`, usado nos shaders.

No PowerShell, na raiz do projeto:

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --release --locked -p larp
```

O resultado é `target\release\aguadecoco.exe`. A primeira linha gera o motor para AVX2, como o do pacote.

O motor do pacote passa por mais uma etapa, a compilação guiada por perfil (PGO). Primeiro sai um motor de medição, com `-Cprofile-generate=<pasta>` e `--cfg=pgo_gen` nas opções do Rust. Ele joga uma volta do benchmark, e o `llvm-profdata merge` junta o resultado. A compilação final recebe `-Cprofile-use=<arquivo>`. Sem essa etapa o jogo funciona igual, só um pouco mais devagar.

Alguns nomes internos ainda vêm do larp e do Vodka. Foram mantidos porque outras partes do programa dependem deles.

## Leia também

- [Apresentação do projeto](../README.md)
- [Notas de versão](../PATCH-NOTES.md)
- [Cores do menu F10](tema.md)
