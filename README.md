# 🥥🍹Agua de Coco🍹🥥

Camada de compatibilidade para Windows x64 que roda o título a partir de uma cópia
que você fornece. Partimos do **Vodka 0.9.2** e seguimos com identidade e ajustes
próprios, focados em um setup específico: **Ryzen 7 7800X3D + RTX 5080 + 4K HDR + DLSS 5 NR**.

> **Aviso:** projeto não oficial. Não tem relação com qualquer empresa, não distribui arquivos do jogo e requer uma cópia legítima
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

O objetivo desse projeto é dar continuidade Vodka com foco especificamente em RTX 5080, todos os testes são feitos na mesma máquina:

- Processador: AMD Ryzen 7 7800X3D
- Placa de vídeo: NVIDIA GeForce RTX 5080 GameRock
- Placa-mãe: ASUS TUF Gaming X670E-PLUS
- Memória RAM: 32 GB (2×16 GB) XPG DDR5 7200 MHz
- SSD Kingston NVMe 1 TB
- Fonte: Gigabyte UD1000GM – 1000 W
- WC: MSI MAG Coreliquid 360mm
- Monitor: Alienware AW3225QF (4K, OLED, 240 Hz, 32")

## Licença

**GPL-3.0-or-later**, a mesma da base. Se este projeto for distribuído, o código
correspondente precisa ser publicado sob a mesma licença.

As bibliotecas de terceiros mantêm suas próprias licenças — veja `licenses/` e
`third-party/`.

## Contribuir

O projeto nasceu focado em um setup. Se você tem hardware parecido e encontrou um
problema, um log ajuda mais que uma descrição: o motor registra decisões de
renderização, uso de VRAM e cada hitch.
