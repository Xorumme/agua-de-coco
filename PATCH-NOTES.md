# Notas de versão

Aqui está o que mudou em cada versão do Agua de Coco, da mais nova para a mais antiga.

| Versão | Situação | Destaque |
|---|---|---|
| [0.1-rc.5](#01-rc5) | Publicada | Launcher novo, imagem mais nítida em 4K e menos peso na placa |
| [0.1-rc.2](#01-rc2) | Publicada | Primeira versão pronta para usar |
| [0.1-rc.1](#01-rc1) | Publicada | Ponto de partida |

As versões rc.3 e rc.4 foram testes internos. O que elas trouxeram está somado na rc.5.

---

## 0.1-rc.5

A maior atualização até aqui. O jogo ganha um launcher em português, o 4K fica mais nítido e a placa de vídeo trabalha menos para chegar à mesma imagem.

### Launcher

- **Tudo em um lugar:** jogar, gráficos, tela e HDR, controles, saves e mods, em português.
- **Predefinições de qualidade**, com uma própria do Agua de Coco. A opção "Personalizada" traz os seus ajustes de volta.
- **Nada se perde:** ele usa as mesmas configurações, os mesmos saves e os mesmos shaders do `Agua de Coco.bat`, que continua funcionando.
- **Atualização automática**, com duas opções: só versões estáveis ou também as de teste (RC). O arquivo é conferido antes de instalar.
- **Benchmark** com o VIrage oficial, já ajustado para 4K com DLSS Qualidade e HDR.

### Imagem

- **Texturas à altura do 4K.** O nível de detalhe agora segue a resolução da tela, e não a da imagem menor que o DLSS amplia.
- **Nitidez mais rápida.** As texturas definidas chegam antes quando há memória livre na placa.
- **Vegetação próxima** não some mais por um quadro com a câmera parada.
- **Cabelo** não brilha mais por inteiro contra o sol.
- **Celular** não provoca mais um salto de brilho ao ser aberto ou guardado.
- **Noites com DLSS 5:** postes, letreiros e faróis mantêm o brilho.

### Desempenho

- **36 shaders mais leves**, entre luz, névoa, nuvens e ray tracing.
- **Volta ao jogo mais suave:** a placa não desacelera mais atrás de menus e telas pretas.
- **Menos espera** no envio de texturas e dados para a placa.
- **Motor compilado para AVX2**, o que faltava nas versões anteriores.

### Estabilidade

- Novas proteções na abertura, na tela de título e na missão do paraquedas.
- Uma tarefa interna do jogo não fica mais esperando sem motivo.

### Menu F10

- Todo em português.
- Nova escolha para o HUD com geração de quadros: nítido ou sem rastro.
- FSR e XeSS saíram. O projeto é feito para placas RTX e usa só o DLSS.

### Registro e medição

- Cada sessão grava um registro na pasta `logs`, e o da sessão anterior é guardado.
- `Medir a placa.bat` mostra quanto cada etapa da imagem custa à placa de vídeo.

### Resultados do benchmark

Medido com o VIrage 0.7.3, em 4K com DLSS Qualidade, HDR e ray tracing ligados, sem geração de quadros. Uma volta completa com cada ajuste, em um único PC (RTX 5080 e Ryzen 7 7800X3D).

| Percurso | Com DLSS 5 | Sem DLSS 5 |
|---|---|---|
| Estrada de Abismo Key | 37,1 FPS | 45,1 FPS |
| Centro de Vice City | 31,8 FPS | 37,1 FPS |
| Costa Atlântica | 33,0 FPS | 39,2 FPS |
| Estrada de Port Gellhorn | 34,9 FPS | 41,6 FPS |
| Casa do Jason | 32,8 FPS | 38,8 FPS |
| Direção em alta velocidade | 29,8 FPS | 35,1 FPS |
| **Média geral** | **32,4 FPS** | **38,4 FPS** |
| 1% mais lento | 23,1 FPS | 26,5 FPS |
| Quadros abaixo de 30 FPS | 22,4% | 3,1% |

**Leitura sincera:** com DLSS 5, a média passa de 30 FPS, mas ainda não é estável, principalmente ao dirigir rápido. Sem ele, estamos longe dos 60 FPS. Essas duas metas continuam sendo o foco das próximas versões.

### Problemas conhecidos

- Árvores e grama podem tremer ou cintilar.
- No HDR, algumas cenas perdem detalhe nas áreas escuras.
- O uso de memória de vídeo cresce em sessões longas.
- Se o jogo for encerrado à força, o DLSS 5 fica desligado na abertura seguinte. Prefira sair pelo menu do jogo.

### Créditos

Parte destas melhorias foi adaptada de outros projetos de código aberto: Tequila, Suspect, VIctory Bogdy, larp-more-better, PengVIn, Coroq, Polka e Vodka. A origem está anotada em cada arquivo.

---

## 0.1-rc.2

- Primeira versão com o programa pronto, sem precisar compilar.
- Menu F10 em português e com a identidade do projeto.
- Ajuste da curva de tons do HDR, com limite de brilho.
- DLSS 5 sem o borrão branco em cenas escuras.

## 0.1-rc.1

- Início do projeto, a partir do Vodka 0.9.2.
- Nitidez das texturas separada do brilho nos tecidos.
- Escolha entre HUD nítido e HUD sem rastro na geração de quadros.
- Primeiro perfil de imagem: nitidez leve, sem desfoque e com sombras mais limpas à noite.
