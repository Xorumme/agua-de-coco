# Notas de versão

Aqui está o que mudou em cada versão do Agua de Coco, da mais nova para a mais antiga.

| Versão | Situação | Destaque |
|---|---|---|
| [0.2.0](#020) | **Estável** | Motor novo, launcher novo, DLSS 5 mais leve e um pacote de consertos de imagem |
| [0.2.0-rc.5](#020-rc5) | Teste | Manchas e fogo sem recortes em quadradinhos |
| [0.2.0-rc.4](#020-rc4) | Teste | Mais folga com DLSS 5 e escuro mais limpo |
| [0.2.0-rc.3](#020-rc3) | Teste | DLSS 5 mais leve, Frame Gen junto com ele e uma queda corrigida |
| [0.2.0-rc.2](#020-rc2) | Teste | Não precisa mais do LMB, e o carregamento em alta velocidade espera menos |
| [0.2.0-rc.1](#020-rc1) | Teste | Motor novo, F10 em português e mais controle do DualSense. Precisa do LMB 0.9.1 |
| [0.1.0](#010) | Publicada | Primeira versão estável: visual novo, conquistas e motor mais regular |
| [0.1-rc.5](#01-rc5) | Publicada | Launcher novo, imagem mais nítida em 4K e menos peso na placa |
| [0.1-rc.2](#01-rc2) | Publicada | Primeira versão pronta para usar |
| [0.1-rc.1](#01-rc1) | Publicada | Ponto de partida |

Da 0.1, as versões rc.3 e rc.4 foram testes internos. O que elas trouxeram está somado na 0.1-rc.5.
A 0.1-rc.6 não chegou a sair: o que ela trazia está na 0.1.0. A 0.2.0-rc.6 também não: ela virou a 0.2.0.

---

## 0.2.0

**Versão estável.** Motor novo, launcher novo e um grande pacote de consertos de imagem. Tudo abaixo é em relação à [0.1.0](#010), e já soma o que saiu nas versões de teste.

**Nesta seção:** [Antes de instalar](#antes-de-instalar-a-020) · [Ajustes de fábrica](#ajustes-de-fábrica-da-020) · [0.1.0 × 0.2.0](#010--020) · [Desempenho](#desempenho-da-020) · [Tudo o que mudou](#tudo-o-que-mudou-na-020) · [Ainda não resolvido](#ainda-não-resolvido-na-020)

### Antes de instalar a 0.2.0

- **Abra o launcher uma vez antes de jogar.** Ele baixa o que falta da NVIDIA e da Microsoft.
- **A primeira abertura demora bem mais.** Ela prepara o jogo para o motor novo e todos os shaders. Só acontece uma vez: deixe terminar.
- **Seus saves e conquistas da 0.1 são copiados uma vez** para a pasta `saves`. Os originais ficam em `data`, como estão. O que você jogar na 0.2.0 não volta para a 0.1.
- **Os ajustes de imagem da 0.1 não são trazidos.** O motor é outro, e ele começa com os ajustes de fábrica abaixo. Refaça os seus no launcher ou no F10. Uma cópia dos antigos fica em `data`, no arquivo `settings-0.1.ini`.
- **Quem já usa uma versão de teste da 0.2.0** mantém os próprios ajustes, os saves e o jogo já preparado.

### Ajustes de fábrica da 0.2.0

Valem para quem instala do zero e para quem vem da 0.1.0. Tudo pode ser trocado no launcher ou no F10.

| Ajuste | De fábrica |
|---|---|
| DLSS | Qualidade |
| Ray tracing | Ligado |
| DLSS 5 | Desligado. Ao ligar, começa em 50 % |
| Ray Reconstruction | Desligado |
| Frame Gen | Desligado |
| Reflex | Ligado, com Boost |
| Tela | 4K com HDR. **Se a sua tela não é 4K HDR, troque antes de jogar** |
| Medidor na tela | Pequeno |

O DLSS 5 e o Ray Reconstruction precisam de arquivos próprios da NVIDIA. O launcher baixa cada um por um botão.

### 0.1.0 × 0.2.0

| | 0.1.0 | 0.2.0 |
|---|---|---|
| Motor | Vodka 0.9.2 | Larp More Better (LMB) 0.9.1, com os nossos ajustes |
| Instalar | Launcher mais a sua cópia do jogo | Igual. Não precisa do LMB nem de outro programa |
| Visual do launcher | Praia de dia ou Cartão-postal | Rio de Janeiro ou Nordeste, com tarde e noite |
| Ajustes | `settings.ini` | O launcher e o F10 mostram os mesmos, guardados em `lmb.toml` |
| Saves | Pasta `data` | Pasta `saves` |
| Shaders | Pasta `cache` | Pasta `shader-cache` |
| DLSS 5 | Trabalha na vez do jogo, em 8 bits | Trabalha ao lado do jogo, em 16 bits |
| Frame Gen com HDR | O menu escolhe entre HUD nítido e HUD sem rastro | Recebe a imagem sem a interface, para o HUD não arrastar |
| DualSense | Vibração no nível do PS5 e botões por situação | Igual, com gatilhos até 200 % e mais força em tiros e batidas |
| Monitor de FPS | Painel simples | Painel novo, com proteção para OLED e modo detalhado em tabela |
| Texturas | As do jogo | As do jogo, ou preparadas para a placa (opcional, cerca de 66 GB) |
| FSR e XeSS | Fora do menu | Fora do menu e não são carregados |

### Desempenho da 0.2.0

Tudo medido em **um só PC** (RTX 5080 e Ryzen 7 7800X3D), em 4K com DLSS Qualidade, HDR e ray tracing. Entre parênteses, o FPS do 1 % de quadros mais lentos. **Aqui o DLSS 5 está sempre em 100 %**, o caso mais pesado.

**0.1.0 contra 0.2.0, as duas estáveis**, medidas em 29 de dezembro de 2026: 24 voltas, 3 por caso para cada versão, alternadas. As duas com os mesmos ajustes de imagem, os de fábrica da 0.2.0, com Ray Reconstruction e Frame Gen desligados:

| Trajeto | DLSS 5 | 0.1.0 | 0.2.0 | Média |
|---|---|---|---|---|
| Cidade | Ligado | 39,6 (34,5) | 42,6 (36,8) | +8 % |
| Cidade | Desligado | 57,8 (48,3) | 57,8 (47,3) | igual |
| Alta velocidade | Ligado | 32,1 (25,1) | 37,4 (27,6) | +16 % |
| Alta velocidade | Desligado | 44,9 (33,3) | 46,7 (32,6) | +4 % |

- Em alta velocidade com DLSS 5, os quadros abaixo de 30 FPS caíram de 27 % para menos de 1 %.
- Sem DLSS 5, o 1 % mais lento ficou cerca de 2 % abaixo do da 0.1.0.
- O jogo usa de 2 a 2,7 GB a menos da memória do PC. Na memória da placa, a diferença vai de 0,4 GB a menos a 0,5 GB a mais.
- Alta velocidade é a parte a 220 km/h do percurso rápido do VIrage, de dia e de noite.

**O que veio depois da rc.1**, cada linha contra a versão anterior, com DLSS 5 e Ray Reconstruction:

| Mudança | Trajeto | Antes | Depois |
|---|---|---|---|
| rc.3: DLSS 5 em fila própria | Centro da cidade | 29,9 (26,9) | 31,6 (27,7) |
| rc.3: DLSS 5 em fila própria | Trecho pesado, a 360 km/h | 29,1 (23,6) | 31,1 (24,6) |
| rc.3: com Frame Gen 2x, quadros reais | Trecho pesado | 26,2 (21,4) | 28,6 (23,6) |
| rc.4: menos disputa na placa | Trecho pesado, a 360 km/h | 30,4 (23,2) | 30,9 (25,2) |
| rc.4: menos disputa na placa | Câmera parada em cinco lugares | 31,1 (26,7) | 31,4 (28,2) |

- Os consertos de imagem que entraram por último custam cerca de 2,6 % de FPS em média e 0,1 GB de memória da placa.
- Dar memória própria a cada imagem de trabalho devolveu cerca de 0,7 FPS, em troca de 0,6 a 0,8 GB de memória da placa.
- **Sessão longa** de 41 minutos (rc.4), com DLSS 5 e Frame Gen 2x: nenhuma queda, e a média foi de 29,4 para 29,0 quadros reais.

**Leitura sincera:** o ganho sobre a 0.1.0 aparece com DLSS 5 ligado. Sem ele, a média é igual na cidade e um pouco melhor em alta velocidade, e os quadros mais lentos ficaram um pouco piores. Cada tabela tem ajustes e percursos próprios, então os números de uma não devem ser comparados nem somados com os da outra. Os 30 FPS com DLSS 5 em 100 % ainda não são constantes nos trechos pesados, e os 60 sem ele continuam sendo meta.

### Tudo o que mudou na 0.2.0

#### Motor

- **Base nova:** Larp More Better 0.9.1, com os nossos ajustes por cima.
- **O Agua de Coco prepara o jogo sozinho.** Os arquivos originais só são lidos, nunca alterados.
- **Todos os shaders são preparados antes de jogar**, em vez de aparecerem no meio do jogo.
- **Carregamento em alta velocidade:** no motor novo, a espera média pelas leituras do disco caiu de 57,5 para 22,6 ms a 360 km/h.
- **Memória da placa:** os dados que o jogo lê em todo quadro têm prioridade para ficar nela.
- **Névoa:** o ajuste de fábrica limita a resolução dela. O ganho é pequeno, e não vimos perda nas fotos comparadas.
- **Só o que uma placa NVIDIA usa é carregado.** FSR, XeSS e outros recursos de AMD e Intel ficaram de fora.

#### Estabilidade

- **Queda da placa de vídeo corrigida:** o jogo podia fechar sozinho com um erro da placa. O defeito apareceu nas primeiras versões de teste da 0.2.0.
- **Explosões:** um efeito que podia travar a placa agora tem limite. O travamento não foi reproduzido aqui.
- **Mais proteções contra quedas** na tela de título, no paraquedas, em interiores, em missões e em listas de objetos cheias.
- **Clima vigiado**, para uma troca de tempo não ficar presa no meio.
- **Ordem corrigida** nas atualizações de memória feitas com antecedência.
- **Esperas entre shaders:** 14 programas gráficos tinham esperas faltando ou desencontradas.

#### Imagem

- **Reflexos em vidro:** com Ray Reconstruction, ele recebe os dados do próprio vidro, e não os da parede atrás. O objetivo é tirar o chuvisco com a câmera em movimento e o tremor nas bordas paradas.
- **Vidro e água:** todos os pontos recebem seu raio de reflexo, sem falhas no meio.
- **Vidros estreitos** ao longe não escurecem por um instante.
- **Vidros vistos de baixo da água** corrigidos.
- **Reflexos:** menos linhas escuras em três tipos de reflexo.
- **Cantos escuros:** menos grão onde chega pouca luz.
- **Texturas:** o detalhe é escolhido pelo tamanho da imagem final, e não pelo tamanho menor usado antes do DLSS.
- **Manchas e fogo:** onde dois objetos se encontram, não saem mais recortados em quadradinhos.
- **Ruas molhadas:** sem pontos claros e escuros sob faróis e postes.
- **Luzes e janelas distantes à noite:** o material delas é lido do jeito certo.
- **Objetos quase transparentes** somem aos poucos, sem piscar.
- **Rastro escuro atrás dos carros:** mais curto e mais claro no asfalto. Ainda dá para ver um pouco.
- **Sombras:** corrigidas sombras de lâmpadas que podiam sair em blocos e o recorte das folhas na sombra do sol. Só aparecem em alguns ajustes de sombra.
- **Bordas escuras:** a opção vale de verdade. Desligada, os cantos da tela ficam claros.
- **Celular do jogo:** fotos e galeria sem a faixa preta. Ainda não conferimos este dentro do jogo.

#### DLSS 5

- **Trabalha ao lado do jogo na placa**, em fila própria. Rende mais FPS sem mudar a imagem. Em troca, a resposta do controle fica cerca de 13 ms mais lenta.
- **Escuro mais limpo:** a imagem passa por ele em 16 bits. O granulado e o véu claro diminuíram bastante.
- **Preto preservado:** o modelo clareava o que devia ser preto. Faixas e fundos escuros ficam bem mais perto do original.
- **O tamanho é escolha sua:** 25, 50, 75 ou 100 %.
- **Vem desligado.** Ao ligar, começa em 50 %, porque em 100 % o jogo ainda não segura 30 FPS o tempo todo.

#### Frame Gen e HDR

- **Frame Gen 2x junto com DLSS 5**, com o Reflex ativo.
- **Legendas, mapa e HUD:** o Frame Gen recebe a imagem sem a interface, para as letras não deixarem rastro.
- **Mais fluido em HDR:** parte das imagens geradas não chegava à tela, mesmo com o contador marcando o dobro. Girando a câmera em 2x, a tela passou de 59 para 72 imagens por segundo sem DLSS 5, e de 58 para 60 com ele.
- **Continua funcionando** quando você clica em outro programa.
- **HUD nítido em HDR** também com DLSS 5.

#### Launcher

- **Visual refeito do zero.** A tela inicial é o Rio de Janeiro, com o Pão de Açúcar: fim de tarde das 6h às 18h e noite depois disso, pelo relógio do PC. Um botão grande de Jogar, o menu no topo e nada piscando.
- **Tema Nordeste**, com rede entre os coqueiros, em Ajustes, Launcher, Tema de cores. Também tem tarde e noite. Os temas antigos saíram, e quem usava um deles abre no Rio.
- **Abertura de TV de tubo**, uma vez por abertura. Um clique ou uma tecla pula, e ela não aparece se o Windows estiver com as animações desligadas.
- **Conquistas na tela inicial:** quantas você já tem e qual foi a última. Um clique abre a lista completa.
- **Imagem, DLSS 5, Frame Gen e HDR** também aparecem na tela inicial. Um clique leva ao ajuste.
- **Tempo de jogo** contado enquanto você joga. Ele e as conquistas são relidos quando o jogo fecha.
- **Letras novas:** o nome em pincel, como letreiro de praia, e o resto em uma letra mais leve.
- **Logo nova:** o coco verde cortado no facão, com canudo de bambu, um coqueiro dentro dele e VI escavado na polpa da tampa. Ela também está no ícone do launcher e do jogo.
- **Predefinições do mais leve para o mais pesado:** Desempenho, Equilibrado, Qualidade, PS5 Pro e Agua de Coco. A "FPS máximos" saiu.
- **Predefinição Agua de Coco:** otimizada para RTX 5080 em 4K, liga o Ray Reconstruction. Não foi testada em outras placas RTX 50.
- **Launcher e F10 mostram os mesmos ajustes.** O que muda em um aparece no outro na próxima vez que abrir. O que não vale neste motor saiu do launcher.
- **Página Saves:** mostra, importa e guarda os saves que o jogo usa. "Usar esta pasta" também vale no jogo.
- **Preparar texturas**, em Ferramentas: converte as texturas do seu jogo para o formato que a placa lê direto. É opcional, ocupa cerca de 66 GB, e pode parar e continuar depois. Para usar outro disco, escreva a pasta em `textures.txt`, ao lado do `aguadecoco.exe`.
- **Componentes da NVIDIA e da Microsoft:** o launcher baixa DLSS, Streamline e DirectStorage. Os arquivos que uma RTX 50 não usa saíram da lista.

#### F10, o menu dentro do jogo

- **Janelas acesas à noite**, de 5 % a 100 %. O padrão é 15 %, e a mudança vale na hora.
- **Proteção para OLED:** ligada, o monitor de FPS muda de lugar e de cor de tempos em tempos, para não marcar a tela. Desligada, ele fica parado na posição que você escolher.
- **Barras de ajuste** podem ser arrastadas.
- **Salvar e reiniciar**, em um botão.
- **Trocas de qualidade com calma:** o menu espera você parar de mexer, e duas trocas ficam 12 segundos separadas.
- **Falta de memória:** se a placa não comporta o tamanho escolhido, a opção volta ao valor anterior e o menu avisa.
- **Aba Tela:** todas as opções de HDR e o HUD nítido ficam nela, sem precisar do modo avançado.
- **Em português**, com os mesmos nomes do launcher.
- **Cores do Rio**, as mesmas do launcher, também no F9.
- A opção "Estilo do menu" saiu: só existe um menu.

#### F9, o monitor de FPS

- **Fundo opaco** e tamanho pequeno, para ler bem em qualquer cena sem ocupar a tela.
- **Fica abaixo do dinheiro**, sem cobrir a informação do jogo.
- **Sem tremer:** anda um ponto por vez, e os números trocam duas vezes por segundo, sem empurrar os vizinhos.
- **Modo detalhado em tabela**, com uma informação por linha: quadros (com gráfico e pior quadro), placa de vídeo, memória da placa, processador, memória RAM, imagem e shaders.

#### DualSense

- **Tiros e batidas** vibram com mais força. A intensidade geral continua ajustável.
- **Gatilhos:** a força vai até 200 %. 100 % é a do jogo.
- **Botões diferentes para cada situação** continuam: a pé, dirigindo, barco, aeronave e drone.
- O controle pode ser ligado depois de abrir o jogo.
- Tudo fica no F10, aba Controles, e volta a valer sozinho na próxima abertura.

#### Conquistas

- **Sons novos, em estéreo:** um teclado para as comuns e uma guitarra para as raras.
- Para usar o seu som, coloque um `achievement-sound.wav` na pasta `saves`.

#### Pastas e arquivos

- **Nomes em inglês**, como nos outros projetos: `game` (o jogo preparado), `engine`, `tools`, `saves`, `shader-cache` e `textures`. Quem usou as versões de teste não precisa fazer nada: as pastas antigas são renomeadas sozinhas.
- `Medir a placa.bat` e `settings-recomendado.ini` saíram do pacote. Eles eram do motor da 0.1.

### Ainda não resolvido na 0.2.0

- Com DLSS 5 em 100 %, os 30 FPS não são constantes nos trechos mais pesados.
- Acima de 200 km/h, o jogo pode parar por um instante para carregar o mapa.
- Com Frame Gen, detalhes de carros em movimento podem deixar um rastro curto, principalmente na sombra.
- Com DLSS 5, luzes de brilho médio, como letreiros e faróis, ficam um pouco mais fracas.
- Trocar várias vezes seguidas a qualidade do DLSS ou o Ray Reconstruction durante o jogo já travou o PC de teste uma vez. A espera entre trocas foi feita por causa disso. Se puder, troque no launcher.
- O programa não tem assinatura digital, então o Windows pode mostrar um aviso na primeira abertura.

### Para voltar à 0.1.0

No launcher, escolha a 0.1.0 na lista de versões. Os saves e as conquistas da 0.1 continuam na pasta `data`. Para ter de volta os ajustes, troque o `settings.ini` que está junto deles pela cópia `settings-0.1.ini`.

### Créditos da 0.2.0

- **Motor:** Larp More Better 0.9.1 e os projetos em que ele se baseia, listados no [CREDITS.md](CREDITS.md). Launcher: a partir do Vodka 0.9.2.
- **Propostas abertas para o LMB:** brunofgmag, Misteriouce, Zaxoosh, ItsJustAGameG e CarpetHead.
- **Consertos de imagem e estabilidade:** Mandy, Coroq, Darner, Darner Native, Vodka Continued, Suspect, Polka, PengVIn e Kelvaroq-Resurrectum. As sombras de lâmpadas são do MaximiliumM e a tradução de shaders é do Exxxy.
- **Ideias e caminhos:** Tequila, no HUD em HDR e no painel detalhado; Beer 0.13.0, no conserto do rastro.
- **DualSense:** Vodka, Vodka Continued e dualsense-ps5-parity, de Chris346logo.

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
Nela, o LMB ainda era obrigatório. Desde a rc.2 não é mais.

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
