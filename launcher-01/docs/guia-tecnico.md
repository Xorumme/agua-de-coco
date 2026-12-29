# Guia técnico

Como instalar, ajustar, medir e compilar o Agua de Coco.

Este guia acompanha a **0.2.0**. O da 0.1.0 continua na [etiqueta dela](https://github.com/Xorumme/agua-de-coco/blob/v0.1.0/docs/guia-tecnico.md).

**Nesta página:** [Requisitos](#requisitos) · [Instalar e abrir](#instalar-e-abrir) · [Pastas](#o-que-há-em-cada-pasta) · [Ajustes](#ajustes) · [Texturas](#texturas-preparadas) · [Problemas](#se-algo-der-errado) · [Compilar](#compilar)

## Requisitos

| Item | Necessário |
|---|---|
| Sistema | Windows 11 de 64 bits |
| Placa de vídeo | NVIDIA RTX |
| Processador | Com suporte a AVX2 |
| Jogo | A sua própria cópia, na versão de Xbox Series |

O projeto é testado em um único PC, com RTX 5080 e Ryzen 7 7800X3D. Outras combinações podem se comportar de outro jeito.

## Instalar e abrir

1. Extraia o pacote em uma pasta só dele, em um SSD.
2. Abra o `launcher-agua-de-coco.exe` e informe onde está o `game_scarlett_master.exe`.
3. Deixe o launcher instalar os componentes que faltam. Entre eles estão os arquivos do DLSS, que a licença da NVIDIA não permite incluir no pacote.
4. Clique em **Jogar**.

Depois disso, o jogo também abre direto pelo `Agua de Coco.bat`.

A primeira abertura demora bem mais: ela prepara o jogo e todos os shaders para a sua placa. Nas seguintes, esse trabalho já está guardado. Os arquivos originais do jogo só são lidos.

### Atualizar

O launcher avisa quando sai uma versão nova e instala com um clique, depois de conferir o arquivo. Em **Ajustes**, na parte **Versão do Agua de Coco**, escolha entre receber só as versões estáveis ou também as de teste (RC).

**Da 0.1.0 para a 0.2.0:** os saves e as conquistas são copiados uma vez para a pasta `saves`, e os originais ficam em `data`. Os ajustes de imagem começam do zero, porque o motor é outro.

## O que há em cada pasta

| Local | Conteúdo |
|---|---|
| `saves` | Saves e conquistas da 0.2.0. **Faça cópia desta pasta.** |
| `lmb.toml` | Os seus ajustes de imagem, tela e controle |
| `data` | Ajustes do launcher e, para quem veio da 0.1, os saves antigos |
| `shader-cache` | Shaders já preparados. Se for apagada, tudo é preparado de novo |
| `game` | O jogo preparado para este motor |
| `engine`, `tools` | O motor e as ferramentas, extraídos do `aguadecoco.exe` |
| `textures` | Texturas preparadas, se você usar essa opção |
| `logs` | Registro das sessões |

## Ajustes

O caminho mais simples é o launcher ou o menu **F10**, dentro do jogo. Os dois mostram os mesmos ajustes. Alguns só valem na próxima abertura, e o menu avisa quando for o caso.

De fábrica vêm DLSS em Qualidade, ray tracing ligado, DLSS 5, Ray Reconstruction e Frame Gen desligados, e tela em 4K com HDR. O arquivo com esses valores está em [`apps/ponte/ajustes-iniciais.toml`](../apps/ponte/ajustes-iniciais.toml).

Se quiser voltar à fábrica, feche tudo, renomeie o `lmb.toml` e abra o jogo.

### Conquistas

Ficam em `achievements.json`, dentro da pasta `saves`, e funcionam sem internet. Para usar outro som, coloque um arquivo WAV chamado `achievement-sound.wav` na pasta `saves`.

### Teclas

| Tecla | O que faz |
|---|---|
| **F9** | Mostra ou esconde o monitor de FPS |
| **F10** | Abre os ajustes |

## Texturas preparadas

No launcher, em **Ferramentas**, o botão **Preparar texturas** converte as texturas do seu jogo para o formato que a placa lê direto. É opcional e ocupa cerca de 66 GB. O trabalho pode parar e continuar depois.

Para guardar em outro disco, escreva o endereço da pasta em um arquivo `textures.txt`, ao lado do `aguadecoco.exe`.

## Se algo der errado

| Sintoma | O que tentar |
|---|---|
| HDR não liga | Ative o HDR nas configurações de tela do Windows antes de abrir o jogo |
| DLSS, DLSS 5 ou Ray Reconstruction não aparecem | Abra o launcher e instale os componentes que ele indicar |
| A primeira abertura parece parada | Espere: ela prepara todos os shaders e demora |
| O jogo não é encontrado | Apague o `game-path.txt` e abra o `.bat` de novo |

Se o problema continuar, [abra um relato](https://github.com/Xorumme/agua-de-coco/issues) com o seu PC, o ponto do jogo e o registro da pasta `logs`. Antes de enviar o registro, veja se ele não mostra nomes de pastas que você prefere manter privados.

## Compilar

| Pasta | O que é |
|---|---|
| raiz (`crates`, `apps`, `shaders`...) | O motor: Larp More Better 0.9.1 com os nossos ajustes |
| `apps/ponte` | O `aguadecoco.exe`, que carrega o motor e o liga ao launcher |
| `launcher-01` | O launcher e os arquivos do pacote |

Você precisa de **Rust** (na versão do `rust-toolchain.toml`), **Visual Studio Build Tools** com o compilador C++ para x64 e **Windows SDK**. Para o launcher, também **Node.js** e **pnpm**.

O motor, no PowerShell, na raiz do projeto:

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --release --locked -p larp --lib
```

O `aguadecoco.exe` leva dentro dele o motor, os ajustes de fábrica e as ferramentas. Antes de compilar `apps/ponte`, aponte estas variáveis:

| Variável | Para o quê |
|---|---|
| `COCO_ENGINE` | `larp_runtime.dll`, que saiu do passo acima |
| `COCO_SETTINGS` | `apps/ponte/ajustes-iniciais.toml` |
| `COCO_TOOLS` | Pasta com as ferramentas de `tools/larp-convert` |
| `COCO_BAKER` | O programa de `tools/larp-baker` |
| `COCO_ICON` | `launcher-01/launcher/src-tauri/icons/icon.ico` |
| `VODKA_BUILD_ID` | Doze letras do commit, um traço e a data em 14 números. O launcher e o `aguadecoco.exe` precisam ter o mesmo |

Alguns nomes internos ainda vêm do larp, do Vodka e do LMB. Foram mantidos porque outras partes do programa dependem deles.

## Leia também

- [Apresentação do projeto](../README.md)
- [Notas de versão](../PATCH-NOTES.md)
- [README original do motor](LMB-README.md)
