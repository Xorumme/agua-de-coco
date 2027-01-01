<div align="center">

<img src="docs/imagens/capa.png" alt="Agua de Coco" width="100%">

**[Baixar](https://github.com/Xorumme/agua-de-coco/releases/latest)** · [Como instalar](#como-instalar) · [O que esperar](#o-que-esperar) · [Desempenho](#desempenho) · [Notas da versão](PATCH-NOTES.md)

</div>

O **Agua de Coco** é um port de GTA VI para Windows, feito para jogar em 4K HDR com ray tracing em placas NVIDIA RTX. Ele roda a versão de Xbox Series que você já tem, com launcher, menu e conquistas em português.

Fiz este port para otimizar o jogo no meu próprio PC, com RTX 5080 e Ryzen 7 7800X3D. Publiquei aqui para que quem tem um [setup parecido](#como-testamos) também possa usar.

<div align="center">
<img src="docs/imagens/launcher.png" alt="Tela inicial do launcher: fim de tarde no Rio de Janeiro, botão Jogar, ajustes de imagem e conquistas" width="820">
</div>

## O que esperar

A versão atual é a **0.2.0**, estável.

| | |
|---|---|
| **Funciona bem** | 4K com DLSS Qualidade, HDR e ray tracing · conquistas com aviso na tela · launcher em português e inglês |
| **Funciona, com ressalvas** | DLSS 5 em 100 %: a média passa de 30 FPS, com quedas nos trechos mais pesados · Frame Gen: pode deixar um rastro curto em carros em movimento |
| **Ainda não chegamos lá** | 60 FPS constantes, com ou sem DLSS 5 |
| **Fora do plano** | Placas de vídeo AMD e Intel |

**Para quem é:** quem tem placa NVIDIA RTX, processador Ryzen e tela 4K HDR, ou algo parecido. FSR e XeSS saíram do menu na 0.2.0, porque preferimos fazer bem uma coisa só. Se a sua placa é AMD ou Intel, outros projetos vão te atender melhor.

## Como instalar

Você precisa de Windows 11, uma placa NVIDIA RTX e a sua própria cópia do jogo, na versão de Xbox Series.

1. Baixe a [versão mais recente](https://github.com/Xorumme/agua-de-coco/releases/latest) e extraia em uma pasta só dela, de preferência em um SSD.
2. Abra o launcher e mostre onde está o jogo. Ele baixa o que falta da NVIDIA.
3. Clique em **Jogar**. A primeira abertura prepara o jogo e os shaders, e demora bem mais que as outras. Dá tempo de buscar uma água de coco.
4. Dentro do jogo, **F10** abre os ajustes e **F9** mostra o FPS.

**Ajustes de fábrica:** 4K com HDR, DLSS em Qualidade e ray tracing ligado. DLSS 5 e Ray Reconstruction vêm desligados. Se a sua tela não é 4K HDR, troque no launcher antes de jogar.

**Já usa a 0.1.0?** Seus saves e conquistas vêm junto. Os ajustes de imagem começam do zero, porque o motor é outro.

## Desempenho

As duas versões estáveis, lado a lado, em uma RTX 5080: 4K com DLSS Qualidade, HDR e ray tracing. O primeiro número é a média de FPS. O segundo é a média do 1 % de quadros mais lentos.

| Trajeto | DLSS 5 | 0.1.0 | 0.2.0 | Média |
|---|---|---|---|---|
| **Cidade** | Ligado | 39,6 · 34,5 | 42,6 · 36,8 | **+8 %** |
| **Cidade** | Desligado | 57,8 · 48,3 | 57,8 · 47,3 | igual |
| **Alta velocidade** | Ligado | 32,1 · 25,1 | 37,4 · 27,6 | **+16 %** |
| **Alta velocidade** | Desligado | 44,9 · 33,3 | 46,7 · 32,6 | +4 % |

O ganho aparece com o DLSS 5 ligado: em alta velocidade, os quadros abaixo de 30 FPS caíram de 27 % para menos de 1 %. Sem ele, a média é igual ou um pouco melhor, e os quadros mais lentos ficaram cerca de 2 % piores.

<sub>24 voltas em 29 de dezembro de 2026, 3 por caso para cada versão, alternadas e com os mesmos ajustes. Ray Reconstruction e Frame Gen desligados. DLSS 5 em 100 %, o caso mais pesado; no jogo, ele começa em 50 %. Mais números nas <a href="PATCH-NOTES.md#desempenho-da-020">notas da versão</a>.</sub>

**Próximas metas:** 30 FPS constantes com DLSS 5 e 60 sem ele. Depois, 60 com ele. São metas, não promessas.

## Como testamos

O tom é leve, a medição não. Estes são os números do desenvolvimento da 0.2.0, em 26 e 27 de dezembro de 2026:

<img src="docs/imagens/testes.svg" alt="360 voltas completas no VIrage 1.0.0, 6 percursos, 41 minutos de sessão longa, 1 PC de teste" width="100%">

| Teste | O que ele responde |
|---|---|
| **Voltas de benchmark** no [VIrage](https://github.com/VIrage-bench/VIrage) 1.0.0, na cidade, na estrada e em alta velocidade | A mudança ajudou ou atrapalhou? |
| **Sessão longa** de 41 min, com 12 passagens por 9 lugares, de dia, à noite e na chuva | Cai? Fica mais lento com o tempo? |
| **Uso real**: abrir o menu, minimizar, trocar a resolução | Algo quebra no dia a dia? |
| **Fotos em 4K** | A imagem mudou onde não devia? |

- Volta com outro programa pesando no PC não conta e é refeita.
- As 360 voltas incluem versões de laboratório e o Larp More Better, medido para comparar. Outras 18 falharam ou foram descartadas.
- A sessão longa foi feita na rc.4, com DLSS 5 e Frame Gen 2x, e não foi repetida na versão final. Não teve quedas do jogo, e a média foi de 29,4 para 29,0 quadros reais.

**Um aviso honesto:** tudo foi medido em um único PC, com GeForce RTX 5080 de 16 GB, Ryzen 7 7800X3D, tela 4K OLED HDR de 240 Hz e Windows 11. Em um PC parecido, a chance de ir bem é maior. Em outros, pode exigir ajustes ou nem abrir.

## Achou um problema?

[Abra um relato](https://github.com/Xorumme/agua-de-coco/issues) com o seu PC, o que aconteceu e em que lugar do jogo. Se puder, mande o registro da pasta `logs`. Quer ajudar com código? Veja [como contribuir](CONTRIBUTING.md).

## Como o projeto é organizado

Do clique em Jogar até a imagem na tela:

```mermaid
flowchart TD
  subgraph A["Antes de abrir"]
    direction LR
    E1["1. Clique em Jogar"]
    E2["2. A ponte prepara"]
    E3["3. O jogo vira programa de PC"]
    E1 --> E2 --> E3
  end
  subgraph B["O motor"]
    direction LR
    E4["4. O motor liga"]
    E5["5. Lê os ajustes"]
    E6["6. Faz o papel do Xbox"]
    E7["7. Traduz os shaders"]
    E8["8. Carrega as texturas"]
    E4 --> E5 --> E6 --> E7 --> E8
  end
  subgraph C["A imagem"]
    direction LR
    E9["9. Desenha a cena"]
    E10["10. Luz, sombra e reflexo"]
    E11["11. DLSS e Ray Reconstruction"]
    E12["12. HDR e cor"]
    E13["13. Frame Gen e tela"]
    E9 --> E10 --> E11 --> E12 --> E13
  end
  A --> B --> C
```

<div align="center">

<a href="https://xorumme.github.io/agua-de-coco/"><img src="docs/imagens/botao-mapa.svg" alt="Abrir o mapa interativo" width="380"></a>

</div>

No mapa interativo dá para procurar qualquer opção ou função e seguir a corrente: de onde ela vem, quem ela afeta e o que muda no jogo. Ele abre no navegador, no PC ou no celular. Há também um [resumo com todas as partes](docs/MAPA.md). Consultamos o mapa antes de mexer em qualquer coisa.

## Créditos

| Parte | Origem |
|---|---|
| Motor da 0.2.0 | [Larp More Better](https://github.com/larp-more-better/larp-more-better) 0.9.1, com os nossos ajustes ([README original](docs/LMB-README.md)) |
| Launcher, e o motor da 0.1.0 | Vodka 0.9.2, que veio do larp ([README original](launcher-01/docs/VODKA-README.md)) |
| Benchmark | [VIrage](https://github.com/VIrage-bench/VIrage) |
| Correções e ideias | Mandy, Coroq, Darner, Suspect, Vodka Continued, Tequila, Beer e outros, citados nas [notas da versão](PATCH-NOTES.md#créditos-da-020) |

Para compilar, veja o [guia técnico](docs/guia-tecnico.md). Código aberto sob a [GPL-3.0-or-later](LICENSE).

<div align="center">
<sub>Projeto independente e não oficial, feito por fã. Nenhum arquivo do jogo é distribuído aqui: é preciso ter a sua própria cópia.</sub>
</div>
