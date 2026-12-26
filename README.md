<div align="center">

<img src="docs/imagens/logo.png" alt="Logo do Agua de Coco: um coco verde aberto, com água espirrando e um canudo" width="280">

# Agua de Coco

**GTA VI no PC, com a imagem em primeiro lugar.**

Um projeto pessoal, em português, feito e testado em um único computador.

[Baixar](https://github.com/Xorumme/agua-de-coco/releases) · [Guia técnico](docs/guia-tecnico.md) · [Notas da versão](PATCH-NOTES.md) · [Relatar problema](https://github.com/Xorumme/agua-de-coco/issues)

</div>

---

## O projeto

O Agua de Coco é uma camada de compatibilidade que roda a versão de Xbox Series do GTA VI no Windows,
a partir de uma cópia que você já tem.

Ele nasceu de uma vontade simples: jogar com a melhor imagem possível em uma tela 4K HDR, sem precisar
decifrar dezenas de opções em inglês.

## Nosso foco

- **Imagem primeiro.** Nitidez, HDR e luz vêm antes de números altos de FPS.
- **Quadro constante.** Preferimos estabilidade a um pico bonito no contador.
- **Tudo em português.** O menu do jogo e o launcher são feitos para quem fala português.
- **Placas NVIDIA RTX.** Os ajustes giram em torno do DLSS e da reconstrução de raios.

### Nossas metas

Sempre em 4K com DLSS Qualidade (imagem gerada em 1440p e ampliada para 4K) e **sempre com HDR**:

| Meta | DLSS 5 | FPS |
|---|---|---|
| Agora | Ligado | 30 estáveis |
| Agora | Desligado | 60 |
| Futuro | Ligado | 60 |

São metas, não promessas: ainda estamos trabalhando para chegar a cada uma delas.

## Testado em um só PC

Preferimos ser sinceros: tudo aqui é testado em **uma única máquina**.

| Peça | Modelo |
|---|---|
| Placa de vídeo | GeForce RTX 5080, 16 GB |
| Processador | Ryzen 7 7800X3D |
| Tela | 4K OLED HDR, 240 Hz |
| Sistema | Windows 11 |

Em um PC parecido, a chance de ir bem é maior. Em outros, pode funcionar, pode exigir ajustes ou pode nem abrir.
Placas AMD e Intel não foram testadas.

## Onde estamos

O projeto está em **fase de testes**, a caminho da primeira versão estável, a **0.1.0**.

A versão atual, **0.1-rc.5**, traz um launcher novo:

<div align="center">
<img src="docs/imagens/launcher.png" alt="Tela de gráficos do novo launcher, com as predefinições de qualidade" width="820">
</div>

**Onde o desempenho está hoje**, em 4K com DLSS Qualidade, HDR e ray tracing:

| DLSS 5 | Média | 1% mais lento |
|---|---|---|
| Ligado | 32,4 FPS | 23,1 FPS |
| Desligado | 38,4 FPS | 26,5 FPS |

Os detalhes estão nas [notas da versão](PATCH-NOTES.md#resultados-do-benchmark).

**O que ainda incomoda:**

- Árvores e grama podem tremer ou cintilar.
- No HDR, algumas cenas perdem detalhe nas áreas escuras.
- O uso de memória de vídeo cresce em sessões longas.

## Como começar

1. Baixe a versão mais recente em [Releases](https://github.com/Xorumme/agua-de-coco/releases) e extraia em uma pasta própria.
2. Abra o launcher e informe onde está o jogo.
3. Deixe-o instalar os componentes que faltam. Os arquivos do DLSS não vão no pacote, por causa da licença da NVIDIA.
4. No jogo, aperte **F10** para abrir os ajustes.

Para compilar por conta própria, veja o [guia técnico](docs/guia-tecnico.md).

## Encontrou um problema?

[Abra um relato](https://github.com/Xorumme/agua-de-coco/issues) com o seu PC, o que aconteceu e em que lugar do jogo.
Se tiver o log, melhor ainda. Como há só uma máquina de teste, nem tudo poderá ser reproduzido ou corrigido.

## Origem e licença

O Agua de Coco parte do **Vodka 0.9.2** e segue por conta própria. O crédito pela base é de quem criou o Vodka e o larp;
o [README original](docs/VODKA-README.md) está preservado aqui.

Código aberto sob a licença [GPL-3.0-or-later](LICENSE). Bibliotecas de terceiros mantêm as próprias licenças.

---

<div align="center">
<sub>Projeto independente e não oficial, feito por fã.<br>
Nenhum arquivo do jogo é distribuído aqui. É preciso ter a sua própria cópia.</sub>
</div>
