<div align="center">

<img src="docs/imagens/capa.svg" alt="Agua de Coco: GTA VI no PC, com a imagem em primeiro lugar" width="100%">

**[Baixar](https://github.com/Xorumme/agua-de-coco/releases)** · [Primeiro gole](#primeiro-gole) · [Bandeiras de hoje](#bandeiras-de-hoje) · [Como a gente testa](#como-a-gente-testa) · [Notas da versão](PATCH-NOTES.md)

</div>

Uma pessoa, um PC e uma teimosia: jogar GTA VI em **4K HDR, com ray tracing e a melhor imagem possível**, sem precisar decifrar dezenas de opções em inglês.

O Agua de Coco roda no Windows a versão de Xbox Series que você já tem. O launcher, o menu dentro do jogo e as conquistas falam português.

## Bandeiras de hoje

Na praia, a bandeira avisa como está o mar antes de você entrar. Aqui é igual.

| | Como está |
|---|---|
| 🟢 **Pode entrar** | 4K com DLSS Qualidade, HDR e ray tracing em uma RTX 5080 · conquistas com aviso na tela · launcher em português e inglês |
| 🟡 **Entre com atenção** | DLSS 5 em 100 %: a média passa de 30 FPS, mas os trechos pesados ainda caem abaixo disso · DualSense, que passou nos testes automáticos mas ainda não em horas de jogo · as versões de teste (RC) |
| 🔴 **Ainda não** | 60 FPS com DLSS 5 |
| ⚪ **Não é nossa praia** | Placas de vídeo AMD e Intel. Não são e não serão o objetivo: [entenda](#para-quem-é) |

## Para quem é

Este projeto existe para **um setup só: placa NVIDIA RTX, processador Ryzen e tela 4K HDR**. Ele está no GitHub porque pode ajudar quem tem um PC parecido.

**Placas de vídeo AMD e Intel não são e não serão nosso objetivo.** Na 0.2.0, as tecnologias que só servem a elas, como FSR e XeSS, saíram do menu e não são carregadas. Assim, todo o trabalho vai para o que usamos de verdade. Se essa é a sua placa, outros projetos vão te atender melhor.

## Como a gente testa

Cada teste responde a uma pergunta diferente. Estes são os números da série **0.2.0**, em 26 e 27 de dezembro de 2026:

<img src="docs/imagens/testes.svg" alt="360 voltas completas no VIrage 1.0.0, 6 percursos, 41 minutos de sessão longa, 1 PC de teste" width="100%">

| Teste | Com o quê | O que ele responde |
|---|---|---|
| **Volta curta**, cerca de 30 s medidos | [VIrage](https://github.com/VIrage-bench/VIrage) 1.0.0 | Esta mudança ajudou ou atrapalhou? |
| **Cidade, estrada e alta velocidade** | VIrage 1.0.0 | O ganho aparece em lugares diferentes? |
| **Sessão longa**, 41 min | Percurso próprio: 12 passagens por 9 lugares, de dia, à noite e na chuva | Cai? A memória enche? Fica mais lento com o tempo? |
| **Uso de verdade** | Roteiro próprio | Abrir o menu, minimizar ou trocar a resolução quebra algo? |
| **Fotos em 4K** | Captura do próprio motor | A imagem mudou onde não devia? |

**As regras da casa**

- Sempre 4K com DLSS Qualidade, HDR e ray tracing. Com DLSS 5, sempre em 100 %.
- Outro programa pesou no PC durante a volta? Ela não vale.
- O número saiu estranho? A volta é repetida.
- As 360 voltas incluem versões de laboratório e o Larp More Better, que medimos para comparar. Outras 18 falharam ou foram descartadas, e não entram na conta.

**O que a sessão longa mostrou:** com DLSS 5 e Frame Gen 2x, nenhuma queda. A média foi de 29,4 para 29,0 quadros reais entre a primeira e a última passagem. A memória da placa ficou entre 11,5 e 12,2 GB. Foi feita durante a preparação da rc.4; a versão seguinte ainda não completou a dela.

## Quanto rende

RTX 5080, 4K com DLSS Qualidade, HDR e ray tracing. O segundo número é a média do 1 % de quadros mais lentos.

| Versão | Situação | Com DLSS 5 | Sem DLSS 5 |
|---|---|---|---|
| **0.1.0** estável | Percurso do VIrage 0.7.3 | 32,7 · 24,4 | 39,2 · 28,2 |
| **0.2.0-rc.4** teste | Centro da cidade | 31,4 · 27,8 | |
| **0.2.0-rc.4** teste | Trecho pesado, a 360 km/h | 30,9 · 25,2 | |

As duas versões foram medidas em percursos diferentes, então não compare uma linha com a outra.

**Para onde vamos:** 30 FPS firmes com DLSS 5 e 60 sem ele. Depois, 60 com ele. São metas, não promessas.

## Primeiro gole

1. Baixe em [Releases](https://github.com/Xorumme/agua-de-coco/releases) e extraia em uma pasta própria. A **0.1.0** é a estável; as **RC** são para quem gosta de testar.
2. Abra o launcher e mostre onde está o jogo. Ele baixa o que falta da NVIDIA.
3. Espere a primeira abertura. Ela prepara os shaders e demora bem mais que as outras.
4. Dentro do jogo, **F10** abre os ajustes.

<div align="center">
<img src="docs/imagens/launcher.png" alt="Tela inicial do launcher, com tema de praia e predefinições de qualidade" width="820">
</div>

## O PC de teste

Tudo aqui foi medido em **uma única máquina**: GeForce RTX 5080 de 16 GB, Ryzen 7 7800X3D, tela 4K OLED HDR de 240 Hz e Windows 11.
Se o seu PC é parecido, a chance de ir bem é maior. Se não é, pode funcionar, pode pedir ajustes ou pode nem abrir.

Algo deu errado? [Conte para a gente](https://github.com/Xorumme/agua-de-coco/issues): seu PC, o que aconteceu e em que lugar do jogo. Se puder, mande o log.

## Do que é feito

| Ingrediente | De quem |
|---|---|
| Motor da 0.2.0 | [Larp More Better](https://github.com/larp-more-better/larp-more-better) 0.9.1, com os nossos ajustes |
| Launcher, e o motor da 0.1.0 | Vodka 0.9.2, que veio do larp ([README original](docs/VODKA-README.md)) |
| Benchmark | [VIrage](https://github.com/VIrage-bench/VIrage): 0.7.3 na 0.1.0 e 1.0.0 na 0.2.0 |
| Correções e ideias | Mandy, Coroq, Darner, Suspect, Vodka Continued e outros, citados nas [notas da versão](PATCH-NOTES.md) |

Para compilar, veja o [guia técnico](docs/guia-tecnico.md). Código aberto sob a [GPL-3.0-or-later](LICENSE).

<div align="center">
<sub>Projeto independente e não oficial, feito por fã. Nenhum arquivo do jogo é distribuído aqui: é preciso ter a sua própria cópia.</sub>
</div>
