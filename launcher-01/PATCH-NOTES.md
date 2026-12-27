# Notas de versão

Aqui está o que mudou em cada versão do Agua de Coco, da mais nova para a mais antiga.

| Versão | Situação | Destaque |
|---|---|---|
| [0.2.0-rc.5](#020-rc5) | Teste | Manchas e fogo sem recortes em quadradinhos |
| [0.2.0-rc.4](#020-rc4) | Teste | Mais folga com DLSS 5 e escuro mais limpo |
| [0.2.0-rc.3](#020-rc3) | Teste | DLSS 5 mais leve, Frame Gen junto com ele e uma queda corrigida |
| [0.2.0-rc.2](#020-rc2) | Teste | Não precisa mais do LMB, e o carregamento em alta velocidade espera menos |
| [0.2.0-rc.1](#020-rc1) | Teste | Motor novo, F10 em português e mais controle do DualSense. Precisa do LMB 0.9.1 |
| [0.1.0](#010) | Publicada | Primeira versão estável: visual novo, conquistas e motor mais regular |
| [0.1-rc.5](#01-rc5) | Publicada | Launcher novo, imagem mais nítida em 4K e menos peso na placa |
| [0.1-rc.2](#01-rc2) | Publicada | Primeira versão pronta para usar |
| [0.1-rc.1](#01-rc1) | Publicada | Ponto de partida |

As versões rc.3 e rc.4 foram testes internos. O que elas trouxeram está somado na rc.5.
A rc.6 não chegou a sair: o que ela trazia está na 0.1.0.

---

## 0.2.0-rc.5

**Versão de teste. Uma correção de imagem sobre a rc.4.**

### Antes de instalar

- Só dois shaders são refeitos na primeira vez que aparecem. Os outros são aproveitados.
- Seus ajustes, saves e o jogo já preparado continuam como estão.

### O que mudou

- **Manchas e fogo:** onde dois objetos se encontram, manchas no chão e fogo em objetos podiam sair recortados em quadradinhos. O defeito foi descrito pelo Mandy e pelo Darner Native; a correção é nossa.

### Desempenho

Igual ao da rc.4.

## 0.2.0-rc.4

**Versão de teste. Um pouco mais de folga com DLSS 5 e uma imagem mais limpa no escuro.**

### Antes de instalar

- A primeira abertura refaz alguns shaders e pode demorar mais. Os outros são aproveitados.
- Seus ajustes, saves e o jogo já preparado continuam como estão.

### O que mudou

- **DLSS 5 com menos disputa na placa:** os cálculos do jogo saem da fila que o DLSS 5 usa. Sem DLSS 5, nada muda.
- **Cenas escuras com DLSS 5:** o granulado e o véu claro diminuíram bastante. Agora a imagem passa por ele em 16 bits, ideia que veio do Mandy.
- **Frame Gen com outra janela ativa:** ele continua funcionando quando você clica em outro programa.
- **Esperas entre shaders:** 14 programas gráficos tinham esperas faltando ou desencontradas. A correção veio do Coroq. Não vimos diferença na imagem.

### Desempenho

Medido em um só PC (RTX 5080 e Ryzen 7 7800X3D), em 4K com DLSS Qualidade, HDR, ray tracing e DLSS 5 em 100 %.
Duas voltas de cada jeito, menos no "Antes" do trecho pesado, que teve uma. Entre parênteses, o FPS do 1 % de quadros mais lentos.

| Teste | Antes | 0.2.0-rc.4 |
|---|---|---|
| Trecho pesado, a 360 km/h | 30,4 (23,2) | 30,9 (25,2) |
| Câmera parada em cinco lugares | 31,1 (26,7) | 31,4 (28,2) |
| Trecho pesado, com Frame Gen 2x | 28,5 (23,7) | 28,7 (23,9) |

Com Frame Gen, os números são dos quadros reais; na tela aparece o dobro.

O ganho é pequeno, e com Frame Gen é quase um empate. No trecho mais pesado, os 30 FPS ainda não são constantes.

## 0.2.0-rc.3

**Versão de teste. O foco é o DLSS 5:** ele agora trabalha ao lado do jogo na placa, em vez de esperar a vez dele.

### Antes de instalar

- A primeira abertura refaz 34 shaders e pode demorar uns 2 minutos a mais. Os outros são aproveitados.
- Seus ajustes, saves e o jogo já preparado continuam como estão.

### O que mudou

- **DLSS 5 em fila própria:** mais FPS com ele ligado, sem mudar a imagem. Em troca, a resposta do controle fica cerca de 13 ms mais lenta. A ideia já existia no Coroq; aqui ela foi feita do nosso jeito.
- **Frame Gen 2x com DLSS 5:** os dois usam essa fila juntos, com o Reflex ativo.
- **Queda corrigida:** o jogo podia fechar sozinho com um erro da placa de vídeo. O defeito existe na rc.1 e na rc.2.
- **Objetos quase transparentes** somem aos poucos, sem piscar. Veio do Mandy.
- **Ruas molhadas, luzes distantes à noite e vidros estreitos:** três correções de imagem, do Coroq e do Mandy. Nas cenas que comparamos, nada piorou, mas o ganho também não apareceu.

### Desempenho

Medido em um só PC (RTX 5080 e Ryzen 7 7800X3D), em 4K com DLSS Qualidade, HDR, ray tracing e DLSS 5 em 100 %.
Entre parênteses, o FPS do 1 % de quadros mais lentos.

| Trajeto | Antes | 0.2.0-rc.3 |
|---|---|---|
| Centro da cidade | 29,9 (26,9) | 31,6 (27,7) |
| Trecho pesado, a 360 km/h | 29,1 (23,6) | 31,1 (24,6) |
| Trecho pesado, com Frame Gen 2x | 26,2 (21,4) | 28,6 (23,6) |

Com Frame Gen, os números são dos quadros reais; na tela aparece o dobro.

## 0.2.0-rc.2

**Versão de teste. O Larp More Better (LMB) deixa de ser obrigatório:** o Agua de Coco agora prepara o jogo sozinho.

### Antes de instalar

- **Abra o launcher uma vez antes de jogar.** Ele baixa o que falta da NVIDIA e da Microsoft.
- Na primeira abertura, o jogo é preparado em `jogo-020`. Os arquivos originais só são lidos.
- **As texturas extras são opcionais.** Se a pasta `packs` do LMB 0.9.1 existir, ela continua sendo usada; sem ela, o jogo abre com as texturas normais.
- Quem já usou a rc.1 mantém os próprios ajustes. Para usar a névoa nova, desligue "Volumetria em resolução total" no F10.

### O que mudou

- **Carregamento em alta velocidade:** a espera média pelas leituras do disco caiu de 57,5 para 22,6 ms, medida a 360 km/h. O FPS é o mesmo.
- **Explosões:** um efeito que podia travar a placa de vídeo agora tem limite. Veio da Vodka Continued. O travamento não foi reproduzido aqui.
- **Memória da placa:** os dados que o jogo lê em todo quadro têm prioridade para ficar nela. Veio do Darner.
- **Névoa:** o ajuste de fábrica passa a limitar a resolução dela. O ganho é pequeno, e não vimos perda nas fotos comparadas.

## 0.2.0-rc.1

**Versão de teste, para quem já usa o Larp More Better (LMB) 0.9.1.** O motor passa a ser o do LMB, com os nossos ajustes por cima.
Se você não tem o LMB, fique na [0.1.0](#010): ela continua sendo a versão estável.

### Antes de instalar

- **Precisa da pasta do LMB 0.9.1 com o jogo já preparado** (`larp.exe` e `packs`). Ela só é lida, nunca alterada. Se não for achada sozinha, escreva o caminho dela em `lmb.txt`, ao lado do `aguadecoco.exe`.
- **Os ajustes de imagem e de controle ficam no F10.** Os do launcher ainda são os da 0.1 e não mudam este motor.
- Na primeira vez, os saves da 0.1 são copiados para `dados-020`. Os originais ficam como estão, e o que for salvo aqui não volta para a 0.1.
- Os shaders deste motor ficam em `cache-020`. A primeira abertura prepara tudo e demora mais.
- Para receber esta versão pelo launcher, escolha as versões de teste (RC) nas configurações de atualização.

### Novidades

- **F10 em português.**
- **DualSense**: força da vibração e botões diferentes para cada situação (a pé, dirigindo, barco, aeronave e drone), no F10, aba Controles. O controle pode ser ligado depois de abrir o jogo.
- **DLSS 5 em 100 %**, no tamanho cheio da imagem.
- **Painel de FPS e memória** com as cores e a fonte do launcher, em fundo opaco para ler bem em qualquer cena.

### Desempenho

Medido em um só PC (RTX 5080 e Ryzen 7 7800X3D), em 4K com DLSS Qualidade, HDR e ray tracing. Uma volta válida por caso.
Entre parênteses, o FPS do 1 % de quadros mais lentos.

| Trajeto | DLSS 5 | 0.2.0-rc.1 | 0.1.0 |
|---|---|---|---|
| Cidade | Ligado | 32,4 (28,9) | 32,5 (29,3) |
| Cidade | Desligado | 44,4 (37,9) | 44,8 (38,7) |
| Alta velocidade | Ligado | 28,7 (22,6) | 27,5 (22,8) |
| Alta velocidade | Desligado | 37,7 (28,1) | 36,4 (29,0) |

Na prática, empata com a 0.1.0 na cidade e fica cerca de 1 FPS à frente em alta velocidade.

### O que já sabemos que falta

- **Pausa de carregamento:** acima de 200 km/h, o jogo pode parar cerca de 2 segundos para carregar o mapa. Apareceu em poucas voltas dos nossos testes, e não vimos isso na 0.1.0.
- Em alta velocidade com DLSS 5, ainda não segura 30 FPS.
- O DualSense passou nos testes automáticos, mas ainda não foi validado em horas de jogo.

### Para voltar à 0.1.0

No launcher, escolha a versão 0.1.0 na lista de versões. Os seus saves e ajustes da 0.1 continuam lá.

---

## 0.1.0

A primeira versão estável. O projeto ganha rosto próprio, conquistas com aviso na tela e um motor que pesa menos no processador.

### Visual

- **Launcher, F10 e F9 com a mesma cara**: dia de sol na praia, com os painéis em turquesa de mar para não cansar os olhos.
- Quem prefere um visual claro pode escolher **Cartão-postal** nas aparências do launcher.
- **Dois idiomas no launcher**: português e inglês.
- **Avisos de travamento em português**: as explicações que ainda apareciam em inglês no launcher foram traduzidas.

### Conquistas

- **Aviso na tela com som** ao desbloquear uma conquista, sem precisar de mod e sem internet.
- **Nome e descrição acompanham o idioma do launcher.** Os nomes em português são tradução nossa.
- Faz parte do motor: não é um mod separado. Se você usar um mod de conquistas conhecido, só ele mostra os avisos.
- O progresso fica guardado junto dos seus saves.
- No F10 e no launcher dá para mudar o volume, desligar ou escolher "Silencioso", que só guarda o progresso.
- O som é próprio do projeto. Para usar outro, coloque um arquivo `achievement-sound.wav` na pasta `data`.

### Imagem

- **Sombra do sol**: mudança para firmar a borda. Nas nossas medições a diferença não apareceu.
- **Exposição automática** mais estável: uma leitura fora de hora podia deixar um ambiente dourado ou uma noite azulada por um instante.
- **Sombras de 16 bits** com o ajuste de profundidade correto.

### Desempenho

- **Motor afinado com o próprio jogo.** O programa foi compilado a partir de uma volta real pelo mapa, para acelerar o que ele mais usa. Na direção em alta velocidade, só essa mudança rendeu 3,4% a mais de FPS e piores quadros mais curtos.
- **5 shaders** de sombra e reconstrução de imagem um pouco mais leves.

### Resultados do benchmark

Mesmo percurso, mesmos ajustes e mesmo PC da rc.5: VIrage 0.7.3, 4K com DLSS Qualidade, HDR e ray tracing ligados, sem geração de quadros. Uma volta completa com cada ajuste.

| Percurso | Com DLSS 5 | Antes | Sem DLSS 5 | Antes |
|---|---|---|---|---|
| Estrada de Abismo Key | 37,3 FPS | 37,1 | 45,8 FPS | 45,1 |
| Centro de Vice City | 31,9 FPS | 31,8 | 37,8 FPS | 37,1 |
| Costa Atlântica | 33,7 FPS | 33,0 | 40,1 FPS | 39,2 |
| Estrada de Port Gellhorn | 34,9 FPS | 34,9 | 42,7 FPS | 41,6 |
| Casa do Jason | 32,6 FPS | 32,8 | 39,4 FPS | 38,8 |
| Direção em alta velocidade | 30,4 FPS | 29,8 | 35,9 FPS | 35,1 |
| **Média geral** | **32,7 FPS** | 32,4 | **39,2 FPS** | 38,4 |
| 1% mais lento | 24,4 FPS | 23,1 | 28,2 FPS | 26,5 |
| Quadros abaixo de 30 FPS | 17,9% | 22,4% | 1,2% | 3,1% |

**Leitura sincera:** o ganho na média é pequeno, perto de 1 a 2%. O que mais muda é a regularidade: com DLSS 5, os quadros abaixo de 30 FPS caíram em cerca de um quinto. Ainda não são 30 FPS totalmente estáveis, e os 60 FPS sem DLSS 5 continuam longe.

### Problemas conhecidos

- Árvores e grama podem tremer ou cintilar.
- No HDR, algumas cenas perdem detalhe nas áreas escuras.
- O uso de memória de vídeo cresce em sessões longas.
- Se o jogo for encerrado à força, o DLSS 5 fica desligado na abertura seguinte. Prefira sair pelo menu do jogo.

### Créditos

As conquistas vieram do larp-more-better, pelo Vodka. As melhorias de sombra e exposição vieram do Tequila e do larp-more-better, e o método de compilação, do Mandy. A lista de conquistas foi conferida na gta.wiki. A origem está anotada em cada arquivo.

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
