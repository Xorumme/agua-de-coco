# Mapa do código

Como o Agua de Coco é organizado: do clique em **Jogar** até a imagem na tela, e quem depende de quem.

O mapa completo tem **116.447 peças** (funções, tipos, campos, constantes e 1.453 opções) e **460.445 ligações**, lidas do código da versão 0.2.0.

## Mapa interativo

Não cabe em uma imagem, então é uma página. **[Abra o mapa interativo](https://xorumme.github.io/agua-de-coco/)** no PC ou no celular. Para usar sem internet, [baixe o arquivo](https://github.com/Xorumme/agua-de-coco/raw/main/docs/mapa-completo.html).

Procure uma opção ou função e toque em **Seguir a corrente**:

- **De onde ela vem:** quem manda nela, o que vem antes disso, e assim até a origem.
- **Quem ela afeta:** quem usa, quem usa quem usa, até o fim.
- **O código:** as linhas de cada passo, e um link para elas aqui no GitHub.
- **Efeito no jogo:** o que pode mudar para quem joga.

## Do começo ao efeito no jogo

```mermaid
flowchart TD
  E1["<b>1. Clique em Jogar</b><br/>A tela do Launcher pede ao programa do Launcher para abrir o jogo."]
  E2["<b>2. A ponte prepara</b><br/>O aguadecoco.exe confere o jogo, junta os ajustes e fixa as nossas opções LARP."]
  E3["<b>3. O jogo vira programa de PC</b><br/>O conversor gera o larp.exe, e ele carrega o nosso motor."]
  E4["<b>4. O motor liga</b><br/>Aplica os consertos no jogo e liga cada parte do motor."]
  E5["<b>5. Os ajustes são lidos</b><br/>O lmb.toml vira opções que o resto do motor consulta."]
  E6["<b>6. O motor faz o papel do Xbox</b><br/>Responde ao jogo no lugar do console: controle, som, saves e disco."]
  E7["<b>7. Os shaders são traduzidos</b><br/>Cada programa de imagem do Xbox vira um programa que a placa NVIDIA entende."]
  E8["<b>8. Texturas e memória</b><br/>As imagens das coisas saem do disco e entram na memória da placa."]
  E9["<b>9. A cena é desenhada</b><br/>Os comandos do jogo viram comandos da placa."]
  E10["<b>10. Luz, sombra e reflexo</b><br/>Os raios calculam a iluminação."]
  E11["<b>11. DLSS e Ray Reconstruction</b><br/>A imagem menor é limpa e aumentada para 4K."]
  E12["<b>12. HDR e cor</b><br/>A cor final é ajustada para a TV ou o monitor."]
  E13["<b>13. Frame Gen e tela</b><br/>Cria quadros extras e entrega tudo no ritmo certo."]
  E1 --> E2 --> E3 --> E4 --> E5 --> E6 --> E7 --> E8 --> E9 --> E10 --> E11 --> E12 --> E13
```

| Etapa | O que aparece no jogo |
|---|---|
| 1. Clique em Jogar | Ainda nada, só o botão |
| 2. A ponte prepara | O jogo abre com os ajustes escolhidos |
| 3. O jogo vira programa de PC | O jogo começa a abrir |
| 4. O motor liga | Some travamento que o jogo teria |
| 5. Os ajustes são lidos | Qualidade, DLSS, HDR e controle do jeito escolhido |
| 6. O motor faz o papel do Xbox | Controle, vibração, som e save funcionam |
| 7. Os shaders são traduzidos | Materiais certos e sem travada de shader |
| 8. Texturas e memória | Texturas nítidas, sem encher a memória |
| 9. A cena é desenhada | A cidade, as pessoas e os carros aparecem |
| 10. Luz, sombra e reflexo | Sombras e reflexos, e a estabilidade deles |
| 11. DLSS e Ray Reconstruction | Nitidez, rastro e rostos |
| 12. HDR e cor | Brilho, contraste e cor |
| 13. Frame Gen e tela | A imagem na tela, com a fluidez que se sente |

## Quem depende de quem

A seta sai de quem usa e aponta para o que é usado. Aqui estão só as ligações mais fortes de cada parte; as outras estão no mapa interativo.

```mermaid
flowchart LR
  P0["Telas do Launcher"]
  P1["Launcher por dentro"]
  P2["Ponte e preparo do jogo"]
  P3["Partida do motor e consertos do jogo"]
  P4["Controle e vibração"]
  P5["Ajustes"]
  P6["F9, F10 e medidor"]
  P7["Papel do Xbox: som, saves, disco"]
  P8["DLSS, Ray Reconstruction e DLSS 5"]
  P9["Frame Gen e ritmo"]
  P10["Ray tracing e sombras"]
  P11["HDR, cor e nitidez"]
  P12["Programas de imagem"]
  P13["Texturas e memória"]
  P14["Placa de vídeo: desenho e filas"]
  P15["Tradutor dos programas do Xbox"]
  P16["Carrega e adapta o jogo"]
  P17["Base comum"]
  P0 --> P1
  P1 --> P0
  P1 --> P2
  P2 --> P10
  P2 --> P16
  P3 --> P13
  P3 --> P16
  P4 --> P6
  P4 --> P7
  P5 --> P4
  P5 --> P6
  P6 --> P5
  P6 --> P14
  P7 --> P13
  P7 --> P16
  P8 --> P9
  P8 --> P14
  P9 --> P8
  P9 --> P14
  P10 --> P13
  P10 --> P14
  P11 --> P6
  P11 --> P14
  P12 --> P14
  P12 --> P15
  P13 --> P12
  P13 --> P14
  P14 --> P12
  P14 --> P13
  P15 --> P12
  P15 --> P16
  P16 --> P2
  P16 --> P17
```

## As partes

| Parte | Efeito no jogo | Onde fica |
|---|---|---|
| **Telas do Launcher** | As telas e os botões que aparecem antes de abrir o jogo | [`launcher-01/launcher/src`](../launcher-01/launcher/src) |
| **Launcher por dentro** | Abrir e fechar o jogo, instalar, atualizar e guardar os ajustes | [`launcher-01/launcher/src-tauri`](../launcher-01/launcher/src-tauri), [`launcher-01/crates/larp-gpu`](../launcher-01/crates/larp-gpu) |
| **Ponte e preparo do jogo** | Se o jogo abre, e com quais ajustes ele começa | [`tools/scarlett-gut`](../tools/scarlett-gut), [`tools/larp-baker`](../tools/larp-baker) |
| **Partida do motor e consertos do jogo** | A abertura do jogo e os consertos de travamentos e defeitos | [`apps/larp`](../apps/larp) |
| **Controle e vibração** | Resposta do controle, vibração e gatilhos | [`crates/larp-hle`](../crates/larp-hle) |
| **Ajustes** | Se o que foi escolhido no Launcher ou no F10 vale de verdade | [`crates/larp-hle`](../crates/larp-hle), [`crates/larp-settings-core`](../crates/larp-settings-core) |
| **F9, F10 e medidor** | O menu F10, o medidor de FPS e a tela de preparar shaders | [`crates/larp-ui-d3d12`](../crates/larp-ui-d3d12), [`crates/larp-ui`](../crates/larp-ui) |
| **Papel do Xbox: som, saves, disco** | Som, saves, conquistas, vídeos e leitura do disco | [`crates/larp-hle`](../crates/larp-hle) |
| **DLSS, Ray Reconstruction e DLSS 5** | Nitidez da imagem, rastro, chiado e os rostos do DLSS 5 | [`crates/larp-gpu`](../crates/larp-gpu) |
| **Frame Gen e ritmo** | Fluidez: FPS mostrado, atraso do controle e engasgos | [`crates/larp-gpu`](../crates/larp-gpu) |
| **Ray tracing e sombras** | Sombras, reflexos e luz; piscadas de luz e sombra | [`crates/larp-gpu`](../crates/larp-gpu), [`crates/larp-hle`](../crates/larp-hle) |
| **HDR, cor e nitidez** | Brilho, cor, contraste e nitidez final | [`crates/larp-gpu`](../crates/larp-gpu) |
| **Programas de imagem** | Travadas de shader e como cada material aparece | [`crates/larp-gpu`](../crates/larp-gpu), [`crates/larp-pipeline`](../crates/larp-pipeline) |
| **Texturas e memória** | Texturas borradas ou que demoram, e memória da placa | [`crates/larp-gpu`](../crates/larp-gpu) |
| **Placa de vídeo: desenho e filas** | Tudo o que é desenhado, o FPS e a estabilidade | [`crates/larp-gpu`](../crates/larp-gpu) |
| **Tradutor dos programas do Xbox** | Se cada material sai igual ao original: pele, cabelo, água, vidro | [`crates/larp-shader`](../crates/larp-shader), [`crates/larp-shader-abi`](../crates/larp-shader-abi) |
| **Carrega e adapta o jogo** | Se o programa do jogo roda no PC sem travar | [`crates/larp-recomp`](../crates/larp-recomp), [`crates/larp-loader`](../crates/larp-loader) |
| **Base comum** | Registro de erros e peças usadas por todos | [`crates/larp-core`](../crates/larp-core), [`packaging/frontier-launcher`](../packaging/frontier-launcher) |

## Como usamos o mapa

1. Antes de mudar algo, olhamos a corrente: de onde vem e quem pode ser afetado.
2. Mudamos uma coisa por vez.
3. Testamos no jogo as partes que a corrente mostrou.
4. Refazemos o mapa e conferimos quais ligações nasceram ou sumiram.

## O que ele não mostra

O mapa mostra quem usa quem, e as ligações vêm do próprio código. Os textos de efeito no jogo foram escritos à mão, um para cada parte: dizem onde olhar, não provam que a imagem muda. Ele também não vê o que o jogo original chama direto na memória.
