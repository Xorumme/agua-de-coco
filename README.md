# Agua de Coco 0.2.0-rc.4: código-fonte

Esta etiqueta guarda o código exato da versão de teste **0.2.0-rc.4**. A versão estável continua sendo a
[0.1.0](https://github.com/Xorumme/agua-de-coco), no ramo `main`.

| Pasta | O que é |
|---|---|
| raiz (`crates`, `apps`, `shaders`...) | Motor: Larp More Better 0.9.1 com os nossos ajustes |
| `apps/ponte` | O `aguadecoco.exe`, que carrega o motor e o liga ao launcher |
| `launcher-01` | O launcher do Agua de Coco e os arquivos do pacote |

O README original do motor está em [docs/LMB-README.md](docs/LMB-README.md), e os créditos em [CREDITS.md](CREDITS.md).
As novidades e os requisitos estão nas [notas da versão](launcher-01/PATCH-NOTES.md).

Para compilar o `aguadecoco.exe`, gere antes a biblioteca do motor (`cargo build --release --locked -p larp --lib`) e aponte
`COCO_ENGINE` para ela e `COCO_SETTINGS` para `apps/ponte/ajustes-iniciais.toml`.

Licença [GPL-3.0-or-later](LICENSE). Nenhum arquivo do jogo é distribuído aqui.
