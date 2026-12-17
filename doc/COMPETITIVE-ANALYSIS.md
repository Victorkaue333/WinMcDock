# Análise competitiva: Doca

> Data: 17/dez/2026 · Mantenedor: Victor Kauê · Status: insumo de planejamento (Fase 0); nada aqui é decisão nem requisito até entrar no PRD ou em ADR.

Objetivo: extrair **ideias** de funcionalidade e de UX de um concorrente, sem copiar o produto. "Doca" é usado só como nome do concorrente analisado.

**Fontes e limites.** (1) 15 capturas de tela do app instalado pelo mantenedor (versão 1.0.41), todas de uso normal. (2) Página pública da Microsoft Store: a busca automática devolveu **só o título** ("Dock para Windows 11", download gratuito); descrição, preço e política não puderam ser lidos. Tudo que consta abaixo vem das capturas. Não houve instalação, automação nem engenharia reversa por parte desta análise; portanto **nada foi verificado sobre como o Doca faz internamente** cada coisa. Capturas citadas por tema (não ficam no repositório): *Ajustes/Seu dock*, *Aparência*, *Posição e espaço*, *Barra do Windows*, *Animações decorativas* (3 telas), *Teclado e atalhos*, *Geral* (2 telas), *Ajuda e privacidade*, *Dock real*, *Popover de mídia* (2), *Popover de indicadores*.

Contexto do WinMcDock usado: guardrails de `CLAUDE.md` §17, RF-001..025 e marco 0.1.0 de [`PRD.md`](PRD.md), [`DESIGN.md`](DESIGN.md) §1, §10, §14, §15, [`PLATFORM-INTEGRATION.md`](PLATFORM-INTEGRATION.md) (PoC-08, 11, 12, 14), ADR-007 e ADR-009, e [`TECHNICAL-DISCOVERY.md`](TECHNICAL-DISCOVERY.md) §6 (GSMTC já pesquisado; não repetido).

## 1. O que o Doca é

- Dock para Windows 11 distribuída pela Microsoft Store, **paga**: teste grátis de 7 dias, depois compra única sem assinatura, com chave de licença colada no app.
- Atualização pela própria Store (procura sozinha e, com o PC parado, atualiza e reabre).
- Telemetria **opcional** (estatísticas anônimas, desligada por padrão, com "ver o que é enviado"). Também há lembretes (no máximo um por dia) e uma faixa de "ofertas e comunicados" que o usuário pode desligar. Rodapé do painel afirma que os ajustes ficam só no PC.
- Dock embaixo/esquerda/direita, uma por monitor, reserva de espaço, auto-ocultar, itens de sistema na própria dock (Iniciar, lixeira, pasta com rótulo, engrenagem, relógio) e modo que oculta a barra do Windows.
- Muito conteúdo "de personalidade": temas sazonais, animações decorativas em pixel art, perfis de dock trocados pela roda do mouse, widgets e uma busca própria.
- **Pontos fortes de UX percebidos:** painel organizado em categorias claras com busca; cada linha tem ícone, título, descrição em frase simples e controle; seleções curtas usam botões segmentados, não menus; temas com prévia em miniatura; prévia da dock no topo de "Seu dock"; textos que explicam o efeito antes de o usuário mexer; cada categoria tem identidade visual própria; tour e página de ajuda.

## 2. Inventário de funcionalidades

| Área | Funcionalidade observada | Captura |
|---|---|---|
| Dock | Itens fixados e abertos com indicador de app aberto; reordenar arrastando; arrastar para fora remove | Seu dock; Dock real |
| Dock | Itens de sistema: Iniciar, lixeira, pasta (Downloads) com rótulo, engrenagem de ajustes, relógio/data | Dock real |
| Dock | Galeria de "peças" (widgets, apps, pastas) que vão para a dock | Seu dock |
| Aparência | Galeria de temas com prévia em miniatura (claro/vidro, escuro, bordas coloridas, bege) e temas sazonais | Aparência |
| Aparência | Personalizar tema: cor, opacidade, borda, brilho, cantos, indicador de app aberto | Aparência |
| Posição e multi-monitor | Posição embaixo/esquerda/direita; escolha do monitor principal; dock em todos os monitores, com borda própria por monitor | Posição e espaço |
| Posição | Reservar espaço (janelas maximizadas param acima da dock); auto-ocultar (e as duas opções interagem: auto-ocultar desliga a reserva) | Posição e espaço |
| Integração com a barra | Três modos: deixar como está, ocultar sozinha, "só a dock"; aviso de que ao sair a barra volta | Barra do Windows |
| Integração com a barra | Iniciar, relógio e indicadores (bandeja) dentro da dock, em chip Completo/Compacto/Mínimo com prévia | Barra do Windows; Dock real |
| Bandeja | Chip com seta que abre popover com ícones de apps; tooltip de rede/Bluetooth | Popover de indicadores |
| Mídia e avisos | Popover de mídia (Spotify): capa, título, artista, progresso, anterior/play/próximo, paginação "1 de 3" entre sessões | Popover de mídia |
| Mídia e avisos | Lista de avisos recentes com contagem, botão "Ver" e atalho para abrir o app de origem; estado vazio explicado | Popover de mídia (2) |
| Teclado | Atalho global de busca própria (apps, arquivos, contas, conversões) | Teclado e atalhos |
| Teclado | Tecla Windows sozinha abre o Iniciar próprio (outras combinações Win+ continuam do Windows) | Teclado e atalhos |
| Teclado | "Levar o foco ao dock" por atalho global; depois setas, Enter e Esc; reordenar com Ctrl+Shift+setas | Teclado e atalhos |
| Widgets | Galeria de widgets com tamanho e cor; pasta de widgets do usuário; "como criar um widget" | Seu dock |
| Perfis de dock | Vários conjuntos de itens trocados por roda do mouse, gesto de dois dedos ou setas; ligação com a sessão de Foco do Windows; pontinho na cor do perfil; um perfil por monitor | Seu dock; Posição e espaço |
| Animações decorativas | Cenários animados em pixel art ao redor da dock (cenário automático por data, personagens, farol, parar na economia de bateria) | 3 telas dedicadas |
| Backups | Backup e restauração dos perfis ("último: hoje, 1 cópia", "ver detalhes") | Geral |
| Atualizações | Via Store, botão "Buscar atualizações" | Geral |
| Licença | Teste de 7 dias, compra, ativação por chave | Geral |
| Idioma e início | Idioma Windows/PT/EN/ES (vale ao reabrir); abrir com o Windows | Geral |
| Comunicação | Lembretes e "ofertas e comunicados", ambos com chave para desligar | Geral |
| Privacidade e ajuda | Estatísticas anônimas (desligadas), site, quadro público de ideias, tour de funções, boas-vindas, desinstalar | Ajuda e privacidade |
| Painel | Busca no topo da barra lateral; barra lateral agrupada ("o dock", "em volta do dock", "o app"); link de ideias e feedback; rodapé com versão e "ajustes ficam só neste PC" | todas |

## 3. Classificação para o WinMcDock

Legenda: **Adotar** = cabe no marco 0.1.0 (Windows x64; Control Center básico) sem dependência nova. **Backlog** = RF sugerido (numeração a confirmar pelo orquestrador) + fase + PoC. **Rejeitar** = conflito com guardrail.

| Ideia | Classe | Detalhe |
|---|---|---|
| Botões segmentados em vez de menu para opções curtas (posição, modo, intensidade) | **Adotar 0.1.0** | `SegmentedControl` já listado em DESIGN §15; afeta Control Center básico (RF-015 parcial / RF-025 opção). Esforço P |
| Rodapé "seus ajustes ficam só neste PC" + versão | **Adotar 0.1.0** | Reforça RNF-009; texto fixo. P |
| Linha padrão ícone + título + descrição curta + controle, cabeçalho de página neutro com título e subtítulo | **Adotar 0.1.0** | `SettingsRow` existente em DESIGN §15; só padronizar. P |
| Busca de ajustes na barra lateral | **Adotar 0.1.0** (condicional) | Já previsto em DESIGN §15 ("pesquisa de configurações"); só se o painel tiver páginas suficientes; filtro local, sem dependência. P/M |
| Prévia viva da dock no topo do painel | **Adotar 0.1.0** (condicional) | `DockPreview` já previsto; custo de renderização extra deve respeitar RNF-004 (render só ao mudar). M |
| Posição embaixo/esquerda/direita | Backlog | RF-001/RF-012 estendidos, Fase 5. Magnificação e tooltips precisam de eixo vertical; PoC nova (AppBar com borda lateral) |
| Dock por monitor, com borda própria | Backlog | RF-012 (hoje "Deveria", Fase 5). DPI misto e hot-plug; sem PoC nova além das já previstas |
| Reservar espaço (AppBar) | Backlog | RF-001/RF-012, Fase 5; `SHAppBarMessage` é API documentada. PoC nova: coexistência de duas AppBars com a barra nativa e restauração em falha (aproveita critérios da PoC-12). G |
| Auto-ocultar | Backlog | RF-013, Fase 5. Regra a copiar da ideia: auto-ocultar e reserva são mutuamente exclusivos. M |
| Chip compacto de bandeja/indicadores (Completo/Compacto/Mínimo) | Backlog | RF-011 estendido, Fase 4. **Limite:** só indicadores do sistema (volume, rede, bateria, idioma); ícones de bandeja de terceiros não têm API pública (PoC-14). Mantém "uma barra só" (DESIGN §1.2) |
| Popover de mídia com GSMTC | Backlog | RF-027 novo, Fase 4/5. Pesquisa de GSMTC já feita; falta PoC-20 (sessão múltipla, capa, custo em idle e coexistência com `WS_EX_NOACTIVATE`). M |
| Aviso/notificação recente no popover | Backlog (Pesquisa) | Ligado a RF-018/PoC-11: ler notificações de terceiros exige permissão do usuário e pode exigir identidade de pacote; sem decisão |
| Galeria de temas com prévia em miniatura | Backlog | RF-015, Fase 5. Respeitar DESIGN §10: tema muda só cor/opacidade/material, nunca dimensão |
| Personalizar tema (cor, opacidade, borda, brilho, cantos, indicador) | Backlog | RF-015, Fase 5. Cantos e brilho tocam tokens de geometria: precisa aval do mantenedor (DESIGN §4). Escolha de cor limitada, para não quebrar contraste (RNF-011) |
| Backup/restauração da config | Backlog | RF-029 novo, Fase 5, junto de RF-017 (a gravação atômica com backup já existe; falta expor exportar/importar JSON). P |
| Atalho global "levar o foco à dock" | Backlog | RF-028 novo, Fase 5. `RegisterHotKey` é API documentada, sem hook, sem admin; recebe `WM_HOTKEY` na thread de plataforma. Risco: conflito com atalhos de outros apps (tratar falha de registro); a Dock é `NOACTIVATE`, então o foco por teclado precisa de PoC (nova PoC-21, ligada à PoC-07) |
| Perfis de dock (conjuntos trocáveis) | Backlog | RF-026 novo, pós-Fase 5; exige schema de config versionado (RF-017). G |
| Itens de sistema na dock: lixeira, pasta com rótulo | Backlog | RF-004/RF-008, Fase 3-5; lixeira via Shell API documentada. M |
| Modo "só a dock" (oculta a barra nativa) | Backlog | RF-016, Fase 5, **condicionado à PoC-12** e a ADR-009 (opcional, reversível, restaurada em saída, falha e `TaskbarCreated`). Padrão continua coexistência. G |
| Iniciar próprio / busca própria por atalho | Backlog | RF-020 (launcher), pós-0.1.0. Busca de arquivos exige índice ou o Windows Search (avaliar com ADR). G |
| Widgets | Backlog (Pesquisa) | RF-030 novo, pós-0.1.0. Pasta de widgets do usuário abre superfície de execução de código de terceiros: exige ADR e revisão de segurança antes de qualquer decisão. G |
| Tour de boas-vindas | Backlog | RF-031 novo, Fase 6. Uma tela única, sem rede. P |
| Atualizações | Backlog | Já coberto por RF-024 (GitHub Releases, manual). Ver rejeição de atualização silenciosa abaixo |
| Idioma (Windows/PT/EN/ES) | Backlog | Já coberto por RNF-015 (idiomas); P |
| Estatísticas de uso, "ofertas e comunicados", lembretes comerciais | **Rejeitar** | Sem telemetria e sem rede por padrão (CLAUDE.md §4, §11, §17; RNF-009, RNF-018); não há objetivo comercial no projeto MIT |
| Tema com marca de jogo/produto de terceiros e temas por data comercial | **Rejeitar** | Sem ativos ou marcas de terceiros (CLAUDE.md §4, §17). Temas sazonais genéricos (sem marca) ficam como ideia de baixa prioridade |
| Licença, teste de 7 dias, chave | **Rejeitar** | Modelo comercial incompatível com MIT e com "sem conta" |
| Atualização automática silenciosa | **Rejeitar** | Proibida pelo CLAUDE.md §17. Verificação manual, com download iniciado pelo usuário, segue em aberto para a Fase 6 |
| Tecla Windows sozinha abre o Iniciar próprio | **Rejeitar** | Exige hook global de teclado (`WH_KEYBOARD_LL`) para interceptar a tecla: invasivo (CLAUDE.md §17). `RegisterHotKey` aceita combinações com Win, mas **não foi verificado** se aceita a tecla sozinha (a tendência documentada é que não). Alternativa aceitável: botão Iniciar na dock via `SendInput` (PoC-08) |
| Animações decorativas ao redor da dock (cenários, personagens) | **Rejeitar** | Violam RNF-002/004/017 (render contínuo e despertares em idle, o contrário de ADR-007) e DESIGN §1.4 (minimalismo, "sem efeito que não carregue informação"). Mesmo com opção de desligar, custa código e superfície de teste |
| Ícone de ajustes e itens com cor por perfil (pontinho colorido) | Backlog baixo | Só dentro de perfis (RF-026). Cor de indicador segue token, não livre |
| Quadro público de ideias / link de feedback | Backlog baixo | Link para GitHub Issues no "Sobre" (sem rede automática) |

## 4. UX do painel de ajustes: o que o Control Center aprende

Comparado a DESIGN §15 (janela ~820x600, sidebar ~200, grupos opacos neutros) e §14 (azul só em estado ativo e foco).

| Padrão do Doca | Veredito | Observação |
|---|---|---|
| Linha: ícone + título + descrição curta + controle à direita | **Adotar** | Descrição diz o efeito em uma frase; já cabe em `SettingsRow` |
| Botões segmentados no lugar de dropdown para 2 a 4 opções | **Adotar** | Menos cliques, estado visível; dropdown só acima de ~5 opções |
| Prévia viva da dock no topo | **Adotar** (já previsto) | Mantém o painel sem cor de categoria; a prévia é o único ponto "colorido" |
| Busca no topo da sidebar | **Adotar** (já previsto) | Filtra linhas e leva ao grupo; teclado completo (RNF-011) |
| Rodapé "ajustes ficam só neste PC" + versão | **Adotar** | Diferencial de privacidade em uma linha |
| Agrupar a sidebar por seção com rótulo ("Dock", "Sistema", "Sobre") | **Adotar** | Combina com a seção Sistema do Show Desktop (RF-025) |
| Estado explicado quando vazio (sem avisos) | **Adotar** | Coerente com "Indisponível nesta versão" de DESIGN §15 |
| Texto de explicação antes do efeito colateral (ex.: "ao sair, a barra volta") | **Adotar** | Obrigatório para RF-016 (ADR-009) |
| Cabeçalho grande com cor e ícone diferente por categoria; ícones de navegação coloridos | **Conflita** | DESIGN §14: azul só em ativo/foco; "evitar excesso de cores"; Control Center usa superfícies neutras. Substituir por cabeçalho neutro com título e subtítulo |
| Botões primários roxos/laranja/verde por página | **Conflita** | Usar só `color.accent` |
| Galeria com prévias em miniatura | **Adaptar** | Boa para temas e para estilos de ícone (Native/Rounded/Glass); sem miniaturas de temas de marca |
| Páginas com conteúdo de personalidade (cenários, personagens) | **Conflita** | DESIGN §1.4 e §15 ("software desktop premium, não painel administrativo" nem brinquedo) |
| Mensagens de venda e licença no painel | **Conflita** | Sem comércio no produto |

## 5. Diferenciais do WinMcDock a manter ou reforçar

- **Código aberto sob MIT** e sem licença paga: usuário e contribuidor veem o que roda.
- **Offline e sem telemetria por padrão**, não "opcional desligada": nenhuma estatística, comunicado ou rede (RNF-009, RNF-018). O Doca já prega privacidade; aqui é garantia estrutural e auditável.
- **Dynamic Magnification** como identidade (RF-006); nenhuma captura do Doca mostrou magnificação.
- **Linux planejado** (RF-023, Fase 7) e abstração de plataforma (ADR-004): o Doca é Store/Windows 11 only.
- **Leveza medida:** metas RNF-001..005 com relatório de benchmark; o Doca traz animações contínuas como recurso. Publicar números só depois de medidos.
- **Distribuição sem Store:** ZIP portátil, SHA-256, build reprodutível (RF-024, RNF-020).
- **Acessibilidade declarada** (RNF-011): as capturas não permitem avaliar a do Doca; é um terreno a reforçar.
- **Show Desktop integrado à dock (RF-025)** e coexistência segura com a barra nativa (ADR-009).

## 6. Recomendações priorizadas

**Para a 0.1.0** (todas pequenas, sem dependência nova, dentro do Control Center básico):

| # | Recomendação | RF/doc | Esforço |
|---|---|---|---|
| 1 | `SegmentedControl` nas opções curtas do Control Center | RF-015 parcial, DESIGN §15 | P |
| 2 | Rodapé "seus ajustes ficam só neste PC" + versão | RNF-009 | P |
| 3 | `SettingsRow` padrão (ícone, título, descrição, controle) e cabeçalho de página neutro | DESIGN §15 | P |
| 4 | Busca de ajustes na sidebar (filtro local), se houver 3+ páginas | DESIGN §15 | P/M |
| 5 | `DockPreview` no topo da página Dock, renderizada só quando algo muda | DESIGN §15, RNF-004 | M |

**Para o backlog** (ordem sugerida):

| # | Recomendação | RF | Fase | Esforço |
|---|---|---|---|---|
| 1 | Dock por monitor + borda por monitor | RF-012 | 5 | M |
| 2 | Posição esquerda/direita + reserva de espaço (AppBar) | RF-001/RF-012; PoC nova | 5 | G |
| 3 | Auto-ocultar | RF-013 | 5 | M |
| 4 | Chip compacto da bandeja e indicadores do sistema (Completo/Compacto/Mínimo) | RF-011; PoC-14 | 4 | M |
| 5 | Popover de mídia via GSMTC | RF-027 novo; PoC-20 | 4/5 | M |
| 6 | Atalho global para levar o foco à dock (`RegisterHotKey`) | RF-028 novo; PoC-21 | 5 | P/M |
| 7 | Galeria de temas com prévia e personalizar tema (cor, opacidade, borda, indicador) | RF-015 | 5 | M |
| 8 | Backup/restauração da config | RF-029 novo, RF-017 | 5 | P |
| 9 | Modo "só a dock" (oculta barra nativa) | RF-016; PoC-12; ADR-009 | 5 | G |
| 10 | Lixeira e pasta com rótulo como itens de sistema; depois perfis de dock (RF-026) | RF-004/RF-008; RF-026 | 3-5 / pós-5 | M / G |

## 7. Não avaliado (viabilidade técnica em aberto)

- **Conteúdo da página da Store:** só o título veio; sem confirmar preço, requisitos ou política de privacidade.
- **Hover, tooltip, Ilha aberta, menu de contexto e subpáginas** ("Personalizar este tema", "Movimento", galeria de widgets): não abertos na observação ao vivo (§8), para não mexer no mouse do mantenedor.
- **Ligação de perfil com a sessão de Foco do Windows:** não identifiquei API pública estável para detectar a sessão; não avaliado.
- **Avisos recentes de apps de terceiros:** depende da API de notificações (permissão do usuário, identidade de pacote); fica em RF-018/PoC-11.
- **Como o Doca oculta a barra e reserva espaço:** não observável por capturas; WinMcDock deve seguir só PoC-12 e API documentada.
- **`RegisterHotKey` com a tecla Windows sozinha:** não testado; comportamento esperado é de recusa.
- **Chip de bandeja com ícones de terceiros:** sem API pública (PoC-14); só indicadores do sistema são viáveis.

## 8. Observação ao vivo (16/dez/2026)

Leitura em modo só leitura do Doca 1.0.41 instalado na máquina do mantenedor (WinUI 3, pacote x64 de ~141 MB), por UI Automation e captura de janela. Sem engenharia reversa e sem nenhuma configuração alterada. Capturas e dumps ficam fora do repositório, porque mostram dados do usuário.

**Consumo medido.** O Doca roda em 2 processos, com a máquina em uso e o cenário animado de Natal ativo:

| Estado (30 s parado) | CPU (1 núcleo) | Working set | Privado | Threads |
|---|---|---|---|---|
| Principal, Ajustes minimizados | 31% | 248 MB | 294 MB | 52 |
| Principal, Ajustes abertos | 57% | 215 MB | 264 MB | 59 |
| Processo auxiliar | 0% | 14–16 MB | 52 MB | 3–5 |

O idle nunca chegou perto de 0%. A causa provável são as animações contínuas. Os valores podem estar inflados pelo uso simultâneo da máquina. Referência para a meta do WinMcDock (RNF-001..005): CPU 0 em repouso e renderização sob demanda (ADR-007). A comparação só vale com os números do WinMcDock medidos na mesma máquina.

**Estrutura da dock observada:**
- A barra ocupa a largura do monitor (1920×66 px) e há uma janela por monitor.
- Sombra, overlay decorativo e tooltip são janelas separadas.
- Ícone de 33 px, com passo de ~47 px.
- Os itens são botões com nome UIA e padrão Invoke.
- No fim da barra ficam a seta de ícones ocultos, um chip de status (o nome UIA é o estado, como "Rede conectada · Bluetooth desligado") e o relógio em 2 linhas.
- Há uma barra opcional de 32 px no topo da tela e uma "Ilha" estilo notch, com HUD de volume, mídia e avisos.

**Ajustes:**
- Janela de 1060×780, sidebar de ~204 px com 3 grupos e 9 páginas.
- Linhas-cartão de ~68 px: ícone, título, descrição e controle à direita.
- Slider que mostra o valor ("33 px").
- Radios em pílula e keycaps para atalhos.
- Textos de ajuda que explicam efeito e segurança ("a barra do Windows sempre volta ao normal").

Isso confirma as recomendações 1, 3 e 5 da §6 e a linha "texto de explicação antes do efeito colateral" da §4.

**Falhas de acessibilidade a evitar no Control Center:**
- Itens da sidebar expostos como texto, sem Invoke/Selection.
- Sliders sem nome UIA.
- Cartões de tema como grupo, sem papel de radio.

Regra para o WinMcDock (RNF-011): todo controle tem nome acessível e o papel certo.

**Itens ainda não classificados** (backlog, sem RF até haver pedido):
- Página "Topo da tela": modos da Ilha, avisos e zona de soltar arquivos. Dependem de RF-018/PoC-11 e de uma segunda janela sempre visível; ficam fora da 0.1.0.
- "Ambientes": perfis de dock com atalhos de troca. Já estão no backlog como RF-026.

## 9. Widgets e ícones

> Observação de 16/dez/2026, só leitura, Doca 1.0.41. Fontes: 4 capturas do mantenedor (galeria "Todos" e "Tempo"; Ajustes → "Seu dock" e "Aparência"), árvore UIA da janela "Widgets" com os 43 cartões e o inspetor de cada um, as abas Apps e Pastas e espaços, e a pasta de widgets de terceiros aberta só para listar. Nada foi alterado: nenhum "Pôr no dock", nenhuma configuração, nenhuma rede. Capturas e dumps ficam fora do repositório (podem mostrar dados do usuário). Nada aqui é decisão nem requisito.

### 9.1 O que o Doca oferece

- **Galeria** em janela própria: busca, 14 categorias com contagem (Tempo 8, Sistema 5, Atalhos e arquivos 6, Ferramentas 7, Agenda 3, Clima 3, Anotações e música 2, IA 3, Jogos 2, Criação, Desenvolvimento, Finanças e Esportes com 1 cada; "No dock" lista os já postos; "Todos" 43). Cada cartão traz uma prévia **viva** e uma frase de descrição.
- **Inspetor por widget** (as mudanças valem na hora): nome; **tamanho no dock** em 4 degraus (Pequeno, Médio, Largo, Faixa); cor (de fábrica + 10); **estilo** próprio do widget (Atividade: Barras/Números/Anéis; Relógio: Digital/Analógico; Bateria: Estado/Anel/Só o ícone; Hidratação: Aquário/Copo; Grupo de apps: Grade/Horizontal/Vertical); opções específicas por tipo; "Ambiente" (perfil de dock onde aparece); "Pôr no dock" e "Tirar do dock". Widget sem opção (Gaveta, Compartilhar) mostra só tamanho, cor e ambiente.
- O próprio inspetor diz: "o tile mostra as primeiras [métricas] que cabem no tamanho dele; a janela mostra todas". **O tamanho define a densidade de informação**, não só a largura. Cada widget tem ainda uma janela/painel de detalhe aberto ao clicar (inferido do texto; não aberto).
- Ajustes → Aparência: "estilo dos widgets" global (fumê discreto × cores vivas).
- Ajustes → "Seu dock": **prévia editável** do dock no topo (tocar num item ajusta; arrastar reordena; arrastar para fora remove) e a "Caixa de peças" com 3 abas:
  - **Widgets**: botão para a galeria e os links "Abrir a pasta dos seus widgets" e "Como criar um widget".
  - **Apps**: lista alfabética de todos os aplicativos instalados (entradas do Menu Iniciar), um clique põe no dock.
  - **Pastas e espaços**: pastas conhecidas (Downloads, Documentos, Imagens, Área de trabalho), "Escolher pasta…", "Escolher arquivo…", e "Espaço pequeno"/"Espaço grande" (espaçadores).
- "Grupo de apps" não é adicionado pela galeria: o cartão diz "botão direito num app › Adicionar a um grupo de apps".

### 9.2 Inventário e viabilidade no WinMcDock

Classes: **A** offline, API pública documentada · **B** offline e pública, mas grava ou lê dado pessoal (exige decisão de persistência e privacidade) · **C** exige rede · **D** exige conta, dado privado ou integração com app de terceiros · **E** sem API documentada ou inviável. A coluna "Custo" é a **proposta** de cadência contra ADR-007; nenhum número foi medido. Nomes de marcas de terceiros foram trocados por descrição genérica.

| # | Widget (descrição genérica) | Categoria | Fonte de dados no Windows | Classe | Custo de atualização (proposta) |
|---|---|---|---|---|---|
| 1 | Relógio digital, com fuso, formato de horas e segundos | Tempo | Relógio do sistema, `GetLocaleInfoEx` | A | Acorda no início do minuto; 1 s só com "segundos" ligado. Já é RF-010 |
| 2 | Relógio analógico | Tempo | Relógio do sistema | A | Igual ao 1 |
| 3 | Segundo fuso | Tempo | `EnumDynamicTimeZoneInformation`, `GetDynamicTimeZoneInformation` | A | Minuto |
| 4 | Cronômetro com voltas | Tempo | Relógio monotônico | A | 0 parado; ~1 s correndo (mais rápido só com detalhe aberto) |
| 5 | Timer (com som no fim) | Tempo | Relógio monotônico | A | Um despertar no fim, sem polling. Aviso/toast em RF-018, fora da 0.1.0 |
| 6 | Pomodoro (foco, pausas, contagem do dia) | Tempo | Relógio + contador local | B | Como o 5; contador do dia é persistência (RF-017) |
| 7 | Contagem regressiva até data | Tempo | Relógio + data escolhida | A | Hora cheia (minuto no último dia) |
| 8 | Barra/anel do dia, semana, mês ou ano | Tempo | Relógio | A | Minuto |
| 9 | Bateria do notebook e de acessórios Bluetooth | Sistema | Notebook: `GetSystemPowerStatus` + `RegisterPowerSettingNotification`. Acessórios: GATT (`Windows.Devices.Bluetooth`), API por dispositivo | A (notebook) · E/B (acessórios: PoC) | Notebook por evento, 0 polling |
| 10 | Atividade: CPU, RAM | Sistema | `GetSystemTimes`, `GlobalMemoryStatusEx` | A | 1–2 s **só com o widget visível**; pausa com dock oculta, sessão bloqueada ou tela desligada |
| 10b | Atividade: GPU, memória de vídeo, disco (atividade, leitura/escrita) | Sistema | PDH ("GPU Engine", "GPU Adapter Memory", "PhysicalDisk"); contadores documentados, variam por driver | A, **Degradado** se o contador não existir | 1–2 s visível; a coleta PDH é a parte mais cara; medir antes |
| 11 | Rede: velocidade de download e upload, com escolha de interface | Sistema | `GetIfTable2`/`GetIfEntry2` (delta de bytes) | A | 1–2 s visível. Mede tráfego local; não faz requisição |
| 12 | Tempo de tela por app, com meta diária | Sistema | `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` + relógio | B | Por evento; mas **guarda histórico de uso por app**: ADR de privacidade e retenção |
| 13 | Espaço livre em disco, escolha de unidade, alerta | Sistema | `GetDiskFreeSpaceExW`; `WM_DEVICECHANGE` | A | Evento de volume + releitura a cada 60 s visível |
| 14 | Grupo de apps numa peça (grade, horizontal, vertical) | Atalhos e arquivos | Itens `App` agrupados (ver 9.6) | A | 0 |
| 15 | Atalho: "o que rodar" = comando, script `.ps1`, link ou URI | Atalhos e arquivos | `ShellExecuteEx` | B | 0. Link e executável como os pins: Adotar com restrição. **Comando/script livre** é execução arbitrária: só via ADR |
| 16 | Favoritos: lista de sites digitada, "abrir em" navegador | Atalhos e arquivos | Lista própria; navegador padrão. Ler favoritos do navegador é dado privado: rejeitar | A (lista própria) | 0. O app não faz requisição |
| 17 | Arquivos recentes de uma pasta, com contagem de novos | Atalhos e arquivos | `ReadDirectoryChangesW` / `FindFirstChangeNotification` | A | Por evento; 0 em repouso. Nomes de arquivo não vão para log |
| 18 | Gaveta de arquivos (soltar e pegar depois) | Atalhos e arquivos | `IDropTarget` + lista de caminhos | B | 0; guarda caminhos |
| 19 | Compartilhar arquivo por e-mail, Bluetooth ou app | Atalhos e arquivos | Share do Windows (`DataTransferManager`) exige identidade de pacote/janela | E para app não empacotado (não verificado) | n/a |
| 20 | Hidratação (copos do dia, meta, semana) | Ferramentas | Contador local | B | 0; persistência local |
| 21 | Conversor de unidades | Ferramentas | Tabela estática embutida | A | 0. Moeda exigiria rede (C) |
| 22 | Tradutor de texto | Ferramentas | Destino do texto não observado; um tradutor sem modelo embutido precisa de serviço online | C (provável) | Texto do usuário sairia da máquina: Rejeitar |
| 23 | Emoji favoritos para colar | Ferramentas | Lista própria + clipboard/`SendInput` | A | 0 |
| 24 | Conta-gotas (cor do pixel; formato de cópia; histórico; atalho global) | Ferramentas | `BitBlt`/`GetPixel` ou `Windows.Graphics.Capture`; `RegisterHotKey` | A | 0 em repouso; custo só durante o uso |
| 25 | Histórico da área de transferência (limite de itens, "esquecer depois de") | Ferramentas | `AddClipboardFormatListener`. O Doca afirma cifrar com a conta do Windows e ignorar itens de gerenciador de senha (declarado pela interface, não verificado) | B, **sensível** | Por evento. Guarda o que foi copiado: ADR; cifrar (DPAPI), retenção curta, nunca ligado por padrão |
| 26 | Capturas de tela recentes (pasta, quantidade) | Ferramentas | Pasta de capturas + notificação de pasta | A | Por evento |
| 27 | Calendário: próximo compromisso, dia/agenda | Agenda | Links ou arquivos `.ics` (links = rede), mais o calendário do Windows | D (+ C com link) | Só a versão "data" cabe em RF-010; compromissos exigem ADR |
| 28 | Lembretes (tarefas rápidas) | Agenda | Lista local | B | 0; persistência local |
| 29 | Feriados e feriadões | Agenda | Tabela embutida por país/ano (dado estático no repositório) | A (manutenção anual) | Dia |
| 30 | Clima agora | Clima | Serviço meteorológico online + cidade | C | Rejeitar por padrão |
| 31 | Clima: condições | Clima | Idem | C | Idem |
| 32 | Clima: previsão | Clima | Idem | C | Idem |
| 33 | Mídia tocando (capa, pausa, pular) | Anotações e música | GSMTC, já pesquisado | A | Por evento. Já é RF-027 (§3), não widget |
| 34 | Bilhete colorido | Anotações e música | Texto local | B | 0; persistência local |
| 35 | Uso de assistente de IA, janela de 5 h | IA | Conta do serviço de IA (botão "Ligar") | D + C | Rejeitar |
| 36 | Uso semanal do assistente de IA | IA | Idem | D + C | Rejeitar |
| 37 | Consumo de tokens de ferramenta de IA | IA | Logs locais da ferramenta (formato do terceiro, sem contrato) | D/E | Rejeitar |
| 38 | Biblioteca de jogos, último jogado | Jogos | Arquivos internos do launcher (formato não documentado) | E | Rejeitar |
| 39 | Placar/mapa e ranking de jogo competitivo | Jogos | Dados do cliente local do jogo (o Doca declara "só leitura, nada sai do PC"); sem API pública | E (+ D) | Rejeitar |
| 40 | Controle de gravação/transmissão | Criação | Servidor WebSocket local do software, com senha digitada no widget | D | Backlog sem prioridade; ADR (conexão a app de terceiros) |
| 41 | Containers (listar, iniciar, parar) | Desenvolvimento | API local do daemon de containers | D | Backlog sem prioridade; ADR |
| 42 | Cotações de moedas e cripto, com gráfico | Finanças | Serviço de cotações online | C | Rejeitar por padrão |
| 43 | Futebol: placar ao vivo, tabela | Esportes | Serviço de dados esportivos online | C | Rejeitar por padrão |

**Leitura do quadro** (a linha 10b faz parte do widget 10):
- **A (19):** 1, 2, 3, 4, 5, 7, 8, 10, 11, 13, 14, 16, 17, 21, 23, 24, 26, 29, 33. O 9 é A só para notebook. Conta feita à mão; revisar se o catálogo mudar.
- **B (8), decisão de persistência:** 6, 12, 15 (comando livre), 18, 20, 25, 28, 34. **Tempo de tela (12) e área de transferência (25)** têm risco real de privacidade.
- **C (6), rede:** 22, 30, 31, 32, 42, 43. **Rejeitados por padrão** (CLAUDE.md §4 e §17; RNF-009, RNF-018). Futuro máximo: provedor **opt-in** desligado por padrão, um domínio fixo, sem localização automática, por ADR e com aval do mantenedor. Nada na 0.1.0.
- **D (6), conta ou terceiro:** 27, 35, 36, 37, 40, 41. Rejeitar ou backlog com ADR.
- **E (3):** 19, 38, 39. Rejeitar.

**Custo de atualização contra ADR-007 e RNF-002/004.** ADR-007 proíbe polling de alta frequência e renderização contínua; RNF-002 pede média abaixo de 0,5% de um núcleo em repouso. Widgets ao vivo (10, 11, 13) forçam amostragem periódica. Regras propostas, **todas por validar em benchmark** (nenhum número medido):
1. O amostrador roda **só com o widget visível** (dock visível, sessão desbloqueada, tela ligada); pausa ao ocultar.
2. Cadência fixa e baixa: 1 s (opção 2 s) para CPU/RAM/rede; 60 s para disco; início do minuto para relógio; **por evento sempre que existir** (energia, pastas, mídia, clipboard).
3. **Redesenhar só se o valor exibido, já arredondado, mudou** (ADR-007/ADR-016). Sem animação contínua.
4. Um timer agregador na thread de plataforma (ADR-012), não um por widget; PDH e `GetIfTable2` em worker, nunca na thread de UI.
5. Orçamento: o conjunto de widgets A ligados ao mesmo tempo fica **dentro de RNF-002** e sem nenhum despertar com a dock oculta. Se não couber, sobe a cadência ou o widget sai do conjunto. Meta só vira resultado com relatório (`doc/templates/TEMPLATE-benchmark-report.md`).
6. ADR-007 pode precisar de emenda: "amostrador periódico de baixa cadência, só visível" como exceção explícita. [PRECISA ESCLARECER: 1–2 s conta como polling de alta frequência para ADR-007?]

### 9.3 Modelo mínimo proposto para widgets

- **Conjunto fechado e interno**, não plugins: enum `WidgetKind` compilado no binário. Sem pasta de widgets, script, WebView, DLL ou carga dinâmica. Cada tipo é código do projeto, revisado como o resto.
- **Como item da dock:** variante `DockItem::Widget(WidgetItem)` ao lado de `Clock` e `ShowDesktop` em `core/dock.rs`. `WidgetItem` guarda `kind`, `size` e opções tipadas (sem mapa livre). O dado ao vivo entra como evento da plataforma, como já ocorre com `AudioState`; o `core` reduz o estado; o `core` não depende de `windows`.
- **Painter:** o widget desenha num retângulo no mesmo caminho CPU (tiny-skia + ab_glyph, ADR-016), com cor e raio dos tokens. Itens de largura variável mudam o layout da dock: verificar contra o código atual (não checado aqui).
- **Tamanho (modelo do Doca, 4 degraus):** um widget ocupa **1, 2 ou N slots**, onde um slot é a largura de um ícone mais o espaçamento (tokens). Proposta: Pequeno = 1 (valor principal), Médio = 2 (valor + rótulo), Largo = 3 (valor + gráfico curto), Faixa = N até um limite. O degrau escolhe **quais campos cabem**. [PRECISA ESCLARECER: quantos slots por degrau; se a magnificação (RF-006) amplia o widget como bloco, só o ícone ou nada; se Faixa existe na primeira versão.]
- **Onde fica:** na página "Dock → Itens" do Control Center (9.4), não numa galeria de janela própria enquanto houver poucos tipos.
- **Estilo e cor:** opções tipadas por widget; cor sai de tokens (DESIGN §10, contraste RNF-011), não de seletor livre.
- **Rede, contas e dado privado:** nenhum tipo do conjunto fixo os usa. Tipos B só com política de retenção escrita e "apagar histórico".

### 9.4 Prévia editável e página "Itens" no Control Center

O padrão do Doca é bom: o desenho do dock serve de **mapa de gerência** (ação sobre o objeto: arrastar, reordenar, tirar), com as peças disponíveis logo abaixo. O usuário vê o que vai ter (WYSIWYG).

Veredito:
- **Deve existir uma página "Itens"** no Control Center (DESIGN §15 hoje só prevê `DockPreview`, não uma página de itens/pins). Mas **não na 0.1.0**: 0.1.0 fica com `DockPreview` **somente leitura** (já recomendado em §6). A página editável vai para o **Backlog**, junto de RF-009 (drag and drop, Fase 5) e RF-017, porque editar exige o mesmo modelo de arrastar da dock real. Antes disso, fixar/desafixar pelo menu de contexto da dock (RF-008).
- **Acessibilidade (RNF-011):** arrastar sozinho não serve; a página precisa de equivalente por teclado e UIA ("Mover para a esquerda/direita", "Remover", foco e nome por item). Não foi verificado se o Doca tem essa alternativa; os dumps UIA anteriores mostram itens da prévia como grupos sem papel claro.
- **"Caixa de peças" com abas Apps / Pastas e espaços** é útil mesmo sem widgets: lista de apps instalados (enumeração de atalhos do Menu Iniciar, sem privilégio), pastas conhecidas e **espaçadores** (RF-004/RF-008, itens de sistema; ver 9.6).
- **Ambientes (perfis, chip "Padrão", "em uso agora", "+"):** já no backlog como RF-026; não antes.

### 9.5 Widgets criados pelo usuário: risco (evidência observada)

A galeria tem "Abrir a pasta dos seus widgets" e "Como criar um widget". A pasta existe no pacote do app, por usuário (`...\LocalState\widgets`), e traz um **exemplo** que mostra o formato de terceiros. Lido (só leitura): um diretório por widget com `widget.json` e um script. O manifesto declara:
- `command`: **linha de comando livre**, no exemplo `powershell -NoProfile -ExecutionPolicy Bypass -File <script>.ps1`;
- `every`: intervalo em segundos (exemplo: 60) em que o Doca **roda o comando de novo**;
- `width`, `color`, `options` (booleanos/valores que viram variáveis de ambiente `DOCA_OPT_*`, mais `DOCA_LANG`);
- saída: o script imprime JSON (título, subtítulo, ícone, progresso, linhas de painel) e uma lista `actions` com `run`, **outro comando** que o clique executa.
O tutorial completo é um link externo (não aberto, para não gerar rede).

Isso é **execução de código arbitrário de terceiros, fora do processo, com os privilégios do usuário, em repetição e sem sandbox**, com `ExecutionPolicy Bypass`. Implicações:
- Contraria CLAUDE.md §4, §11 e §17 (superfície de execução de terceiros; sem privilégio extra, sem injeção). Pior que `unsafe`: nenhuma garantia de memória ou de rede.
- A pasta é gravável por qualquer programa do usuário: serve de **persistência** (um arquivo ali é executado a cada N segundos por um processo confiável e permanente).
- Custo: um processo PowerShell a cada `every` segundos por widget (alto contra ADR-007/RNF-002; não medido).
- O widget "Atalho" do próprio catálogo oferece comando/script livre, que é a mesma superfície (item 15).

**Classificação: Rejeitar** para 0.1.0 e para o conjunto inicial. Qualquer extensibilidade futura só como widgets **declarativos**, de dados (JSON ligado a um catálogo fechado de fontes internas, sem comando, sem script, sem rede, sem acesso a arquivo), **por ADR próprio e revisão de segurança do Opus** (CLAUDE.md §11, §15), com validação estrita da entrada externa e limites de recurso. Nunca código carregado.

### 9.6 Ícones

O que o Doca faz e o que o WinMcDock tem hoje (RF-003, RF-021, RF-018, DESIGN §10):

| Capacidade observada no Doca | WinMcDock hoje | Classe | RF / nota |
|---|---|---|---|
| Slider "tamanho dos ícones" (valor exibido em px) | Tokens preliminares "configuráveis" (DESIGN §10); sem UI | **Backlog** | RF-015 (Fase 5); dimensão definitiva só com aval. [PRECISA ESCLARECER: a 0.1.0 oferece seletor de tamanho (p. ex. 3 degraus em `SegmentedControl`) ou só o token?] |
| "Folga da barra" (espaço vertical em volta dos ícones) | Não existe | **Backlog** | RF-015; toca tokens de geometria (DESIGN §4). [PRECISA ESCLARECER: espaçamento vertical é configurável?] |
| Selo de não lidas lido do título da janela, "(3) Nome" | Não existe; RF-018 em Pesquisa | **Backlog** | RF-018. Barato: o título já é lido para RF-005 (API documentada, sem permissão). Privacidade: extrair só o `(N)` do início, nunca guardar nem logar o título. Heurística: só vale para apps que põem o número no título |
| Selo com avisos do Windows (com permissão do usuário) | Não existe | **Backlog (Pesquisa)** | RF-018/PoC-11: pode exigir identidade de pacote |
| Peça **pasta** (rótulo, contagem de novos); pastas conhecidas; escolher pasta/arquivo | Não existe | **Backlog** | RF-004/RF-008, Fase 3-5; abrir é `ShellExecute` |
| **Espaçadores** pequeno e grande | `DockItem::Divider` existe | **Backlog** | Variante de largura do `Divider`; RF-004. [PRECISA ESCLARECER: espaçador separado do divisor?] |
| **Grupo de apps** (pilha em grade, horizontal ou vertical), criado pelo menu de contexto | Não existe | **Backlog** | Sugestão **RF-032** (a confirmar): popover a partir de um grupo ou pasta; depende de popover (RF-011/RF-027), RF-008 e RF-009 |
| Lista de apps instalados para fixar (aba Apps) | Pin por menu de contexto/arrastar | **Backlog** | Entra na página "Itens" (9.4) |
| Estilos de ícone com miniatura | RF-021 (Native, Rounded Deve; Glass Pesquisa) | **Adotar 0.1.0** (Native e Rounded, já no PRD); galeria de miniaturas: Backlog | Sem ativo de terceiros (DESIGN §16) |
| Indicador de app aberto em ponto; cor por ambiente | RF-007 (ponto, token) | **Adotar 0.1.0** o ponto; cor por ambiente com RF-026 | |
| Nome acessível no botão; imagem do ícone sem nome (falha no Doca) | A definir | **Adotar** como regra | RNF-011: botão com nome UIA; imagem decorativa |
| Animação decorativa em ícones | n/a | **Rejeitar** | §3, DESIGN §1.4 |

### 9.7 Recomendação

- **0.1.0:** nenhum widget novo. Relógio e data (RF-010, `DockItem::Clock`) já são o único widget justificado. Sem `DockItem::Widget`, sem pasta de widgets, sem galeria. Ícones: estilos Native e Rounded (RF-021) e indicador de app aberto; tamanho só como valor de token, salvo decisão do mantenedor. `DockPreview` somente leitura.
- **Backlog, ordem sugerida:** (1) página "Itens" com prévia editável (RF-009/RF-017); (2) widgets A de baixo custo: Bateria, Atividade (CPU/RAM/rede), Espaço em disco, Timer/Cronômetro/Pomodoro, Contagem regressiva; (3) pasta, espaçador e grupo de apps como itens (RF-004/RF-008, RF-032); (4) selo de não lidas por título (RF-018); (5) tipos B (tempo de tela, área de transferência) só após ADR de privacidade.
- **ADR obrigatório antes de qualquer widget:** "Widgets internos de conjunto fechado: modelo, cadência de amostragem e proibição de código de terceiros", com revisão de segurança do Opus e, se confirmado, emenda a ADR-007. Rede opt-in e widgets declarativos seriam ADRs separados, depois.

**Texto proposto para o PRD (numeração a confirmar pelo orquestrador; RF-026..029 e 031 já constam como sugestões em §3):**

> **RF-030 — Widgets internos da dock** · Poderia · pós-Fase 5 · depende de RF-017, RF-009 e de ADR de widgets.
> A dock pode exibir um conjunto **fixo e embutido** de widgets de leitura (bateria, CPU/RAM/rede, espaço em disco, relógio, cronômetro/timer, contagem regressiva), em 1, 2 ou N slots, escolhidos no Control Center. Nenhum widget usa rede, conta de terceiros ou carrega código externo; a amostragem periódica só roda com o widget visível.
> - DADO que um widget de sistema está no dock e visível, QUANDO o valor exibido muda, ENTÃO só ele é redesenhado e nenhum quadro é desenhado sem mudança (ADR-007).
> - DADO que a dock está oculta ou a sessão bloqueada, QUANDO o intervalo vence, ENTÃO nenhum amostrador acorda.
> - DADO que um contador de desempenho não existe no sistema, QUANDO o widget carrega, ENTÃO aparece "Indisponível" (Capabilities: Degradado), sem erro silencioso.
> - DADO que existe arquivo ou pasta de widget de terceiros na máquina, ENTÃO o app o ignora: não há mecanismo de extensão.

### 9.8 Custo do Doca medido nesta observação

| Estado (30 s, uma amostra, máquina em uso) | CPU (1 núcleo) | Working set | Privado | Threads |
|---|---|---|---|---|
| Doca principal, janela Widgets **fechada**, Ajustes abertos | 29,7% | 116,9 MB | 295,6 MB | 56 |
| Doca principal, janela Widgets **aberta** | **NÃO MEDIDO** | NÃO MEDIDO | NÃO MEDIDO | NÃO MEDIDO |

A janela Widgets estava aberta na primeira leitura e o mantenedor a fechou antes da amostra; reabri e fechei depois só para a leitura dos inspetores, sem medir. Logo **não há comparação aberta × fechada** e nenhum custo de widget isolado pode ser afirmado; o número inclui o cenário animado do Doca e não é atribuível aos widgets. Mesma amostra: 3838 handles, GDI 149, USER 134; processo auxiliar 0,0% de CPU e 15,5 MB de working set. Custo de processos de widget de terceiros (um PowerShell a cada `every` s): NÃO MEDIDO.

### 9.9 Não observado

- Janela de detalhe de cada widget (aberta ao clicar no dock) e os valores das listas (ComboBox) de cada inspetor: só os rótulos e os tipos de controle foram lidos.
- "Como criar um widget" (link externo, não aberto), formato completo do JSON de saída e das `actions`.
- Origem real dos dados dos widgets de rede (Tradutor, Clima, Cotações, Futebol, IA, calendário por link): só a descrição do cartão.
- Largura em px de cada degrau de tamanho e comportamento com magnificação.
- Se a prévia editável oferece alternativa de teclado.
- O dock mudou durante a leitura (o contador "No dock" foi de 1 para 2 entre dois dumps): ação do mantenedor, não desta análise.

## 10. Ilha, mídia e volume

Observação ao vivo do Doca 1.0.41 (16/dez/2026) com UI Automation, captura de janela e mouse só sobre superfícies do Doca. Capturas e dumps ficam fora do repositório (mostram música e avisos do mantenedor); aqui só há descrição genérica. Medidas são estimadas por UIA e por imagem.

### 10.1 Anatomia e estados da Ilha

Uma única janela WinUI de 452×310 px, centrada no topo do monitor, sempre presente e topmost (estilos `TOPMOST|TOOLWINDOW`, sem `LAYERED` nem `NOACTIVATE`; o fundo transparente vem da composição). Ela é clique-atravessa fora do painel. Estados observados:

| Estado | Medida (estimada) | Conteúdo |
|---|---|---|
| Recolhido, com mídia | pílula ~230×20, colada ao topo, cantos inferiores arredondados | capa 14 px, título da faixa, glifo de equalizador (5 barras animadas, cor de destaque) |
| HUD de volume | mesma pílula | ícone de alto-falante, "Volume", barra fina de ~55 px, porcentagem. O grupo UIA se chama "Volume 97%" (nome acessível com o nível) |
| Expandido (cartão de mídia) | ~400×206, cantos inferiores ~28 px | capa 64 px, app de origem, faixa, artista, tempo decorrido, barra de posição, tempo total, anterior (36 px), tocar/pausar (44 px), próxima (36 px), equalizador; linha "Avisos recentes · N" com botão "Ver" |
| Linha de aviso recente | dentro do cartão, ~28 px | último aviso com app de origem, texto truncado e botão "abrir" (visto na captura do mantenedor) |
| Lista "Avisos recentes" | menu de ~731×372 num popup à parte, abaixo do cartão | até 10 itens "app · texto, há N min" (item com contador de mensagens não lidas) e uma linha final "Limpar" |

**Comportamento medido:**
- **Expansão:** passar o mouse sobre a pílula. Levou de ~0,2 s a ~2 s para abrir nas amostras (dwell variável) e ~0,9 s de animação. Com o cursor parado fora de movimento ela recolheu sozinha em ~3 s; com micro-movimentos sobre a pílula ficou aberta por todo o teste (9 s). Conclusão provável: a Ilha segue o movimento do ponteiro, não só a posição.
- **Recolhimento:** ao tirar o ponteiro. Com a lista de avisos aberta o cartão não recolheu em 6 s.
- **HUD de volume:** apareceu em ≤250 ms depois da mudança (primeira leitura), ficou ~1,7 s e sumiu sozinho. Não expandiu o cartão, não pegou foco (o primeiro plano seguiu no app do usuário) e foi acionado por mudança externa, não por gesto no Doca.
- **Lista de avisos:** abre por "Ver" como menu popup que **não rouba o foco** e fechou sozinho ao ficar sem uso. "Dispensar" e "Limpar" **não foram acionados** (apagariam avisos do mantenedor, sem desfazer).
- **Ajustes → "Topo da tela":** 3 modos (Ilha com a barra · Só a Ilha · Nada no topo); "Ilha sempre à mostra" (mostra o próximo compromisso e, no hover, timers rápidos); 5 avisos curtos opcionais (Downloads, Capturas de tela, Bateria, Próximo compromisso, Volume e brilho); zona de soltar arquivos (guarda o caminho, não cópia) com alvo tracejado perto do ponteiro. O aviso amarelo da página diz que a Ilha cobre o meio da barra de título de janelas maximizadas.

**Menu de contexto de um app aberto no dock** (popup desenhado dentro da janela do dock, ~231 px, linhas de ~28–35 px, fechou com Esc): "Manter no Dock", "Executar como administrador", "Opções", "Mostrar janela", "Minimizar", "Fechar janela". **Hover** em app aberto mostra um cartão de pré-visualização de ~270×180 (título, botão fechar, miniatura viva da janela) em janela própria. Quanto a arrastar: a página "Seu dock" diz "arraste para mudar a ordem, ou para fora do dock para tirar" na prévia editável, e "clique numa peça e ela vai para o dock" na Caixa de peças. Não vi arrastar direto na barra (nenhum arrasto foi executado; os itens só expõem Invoke).

### 10.2 Fontes de dados no WinMcDock e classificação

| Elemento | Fonte | Viabilidade | Classe |
|---|---|---|---|
| Volume e mudo | Core Audio. Já existe em `platform/windows/audio.rs`: `watch_volume` (callback `IAudioEndpointVolume`, por evento, sem polling) e o `VolumeChanged` em `application/shell.rs` | Pronta; falta só a apresentação | **Adotar na 0.1.0** (HUD, §10.4) |
| Mídia (capa, faixa, artista, posição, play/pause/próxima/anterior) | GSMTC: `Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager`. O crate `windows` 0.101 expõe com a feature `Media_Control` (confirmada no `Cargo.toml` do crate; hoje ela **não** está ligada no `desktop/Cargo.toml`). Eventos `CurrentSessionChanged`, `MediaPropertiesChanged`, `PlaybackInfoChanged`, `TimelinePropertiesChanged`; comandos `TryTogglePlayPauseAsync`, `TrySkipNextAsync`. Sem polling, sem identidade de pacote | Provável, falta PoC-20 (várias sessões, capa, custo em idle, coexistência com `WS_EX_NOACTIVATE`). A posição exige extrapolar entre eventos com o relógio, não polling | **Backlog** (RF-027, Fase 4/5) |
| Notificações recentes | `UserNotificationListener`: exige consentimento do usuário e, na prática, identidade de pacote (MSIX), então é **provavelmente bloqueado para um `.exe` sem pacote**. Não testado | Incerto; decidir em PoC-11 e RF-018 | **Backlog (pesquisa)**; não prometer. Avisos **próprios** (captura salva, download concluído) não precisam da API |
| Equalizador animado | animação decorativa contínua | custa CPU (ADR-007) | **Rejeitar** como padrão; só um glifo estático ou animado durante reprodução e com a Ilha visível |
| Zona de soltar arquivos, timers rápidos, próximo compromisso | sem fonte de dados definida (calendário e timers são widgets, §9) | fora do escopo | **Backlog** (depende do ADR de widgets) |
| Dispensar/limpar avisos | estado local do app | simples se o resto existir | **Backlog** |

### 10.3 Custo medido do Doca

Uma amostra de 30 s cada, máquina em uso, `measure.ps1`, processo principal: Ilha **recolhida** 39,4% de um núcleo (WS 221 MB, privado 339 MB, 54 threads); Ilha **expandida por hover** (cursor com micro-movimentos sobre a pílula durante a amostra, expansão não confirmada quadro a quadro) 40,1% (WS 222 MB, 53 threads). Processo auxiliar 0% e 14 MB nos dois casos. A diferença de ~0,7 ponto está dentro do ruído; o custo alto vem do conjunto (animação contínua do cenário e da dock), não da Ilha isolada. Não dá para afirmar o custo da Ilha sozinha. Meta do WinMcDock: 0% em repouso, nenhum quadro sem mudança (ADR-007).

### 10.4 Proposta: HUD de volume do WinMcDock (0.1.0 se couber)

**Hoje:** o item de volume do dock ajusta com a roda (2% por entalhe) e alterna mudo com o clique; mudanças externas já chegam por `watch_volume`. Falta feedback visual do nível.

**Proposta:** uma pílula discreta acima do item de volume (ou do centro do dock se o item não estiver visível):
- ícone (mudo, baixo <34%, médio <67%, alto), barra de nível e porcentagem em tokens (DESIGN.md §14), com Segoe UI Variable;
- aparece em qualquer mudança do nível ou do mudo (roda, tecla de mídia, mixer do Windows) e some sozinha após ~1,4 s; nova mudança reinicia o prazo e só atualiza a barra;
- desenhada pelo painter existente do Dock (CPU, tiny-skia), como uma camada a mais da mesma superfície layered, sem janela Slint nova; um temporizador de disparo único, **0 quadros e 0 CPU fora da janela de ~1,4 s** (ADR-007);
- segue o tema e o reduce-motion (sem animação de entrada com reduce-motion: aparece e some em corte, ou com fade curto de ~100 ms sem ele);
- acessível: expor o nível como nome UIA ("Volume 42%", como o Doca faz) e disparar um evento de região viva/`UIA_AutomationPropertyChanged` quando o nível mudar, se a ponte UIA do Dock permitir. Se não for viável na 0.1.0, registrar como pendência de RNF-011, não esconder.

**Esforço estimado:** pequeno-médio (~1 dia de implementação mais testes): estado `hud_until` em `core`/`application`, uma função de desenho no `dock_painter` e um timer; sem dependência nova nem `unsafe` novo. O UIA pode estender um dia.

**Comparação:**

| | Doca | Flyout nativo do Windows | WinMcDock (proposta) |
|---|---|---|---|
| Onde | na Ilha, no topo do monitor, longe do item de volume | canto inferior esquerdo/central, sobre a barra | junto ao item de volume, na dock |
| Latência | ≤250 ms (amostra) | imediata | ≤1 quadro após o callback (alvo, **não medido**) |
| Duração | ~1,7 s | ~2–3 s | ~1,4 s, configurável depois |
| Foco | não rouba | não rouba | não rouba (`WS_EX_NOACTIVATE`, `MA_NOACTIVATE` já usados) |
| Acessibilidade | grupo UIA "Volume 97%" | anuncia | UIA com o mesmo padrão, por RNF-011 |
| Custo ocioso | janela WinUI sempre viva | zero | zero |

**Para fazer melhor que o Doca:** (1) latência: callback do Core Audio direto para o painter, sem trazer a Ilha inteira; (2) sem roubo de foco nem janela extra; (3) DPI por monitor: posicionar e dimensionar pelo DPI do monitor do dock (RF-012), sem a janela de 452×310 cobrindo 310 px do topo; (4) alcance por teclado: o item de volume focável por Tab/atalho, Setas ajustam ±2%, `M` ou Enter alterna mudo, com a mesma pílula; (5) o HUD também aparece para mudança externa, mas respeita "não incomodar" se a janela do usuário estiver em tela cheia.

### 10.5 A Ilha para o WinMcDock: notas de backlog

- **Janela separada:** topmost layered como `dock_window`, `NOACTIVATE`, criada só quando há evento (mídia tocando, aviso próprio, HUD) e destruída ou escondida ao fim; **0 CPU quando ociosa**, sem animação contínua. Posição e DPI pelo monitor principal.
- **Dependências:** mídia espera PoC-20 e RF-027; notificações de terceiros esperam PoC-11 e RF-018 (se bloqueado, a Ilha mostra só avisos próprios). `Media_Control` entra por ADR-004 (mesmo crate `windows`) com revisão do Opus por tocar WinRT e FFI em `platform/windows/`.
- **Nunca:** equalizador animado permanente, cenários ou personagens, estatísticas, rede.
- **Texto proposto para o PRD (numeração a confirmar):**

> **RF-027 — Mídia na dock** · Poderia · Fase 4/5 · depende de PoC-20.
> A dock pode mostrar a mídia em reprodução (capa, faixa, artista, posição, anterior/tocar/próxima) lida por GSMTC, atualizada só por evento.
> - DADO que há sessão de mídia e o usuário abre o cartão, QUANDO a faixa muda, ENTÃO o cartão atualiza sem polling.
> - DADO que não há sessão de mídia, ENTÃO nenhum elemento de mídia aparece e nenhum assinante consome CPU.
> - DADO uma capa indisponível, ENTÃO mostra o ícone do app (Degradado, RF-022).
>
> **RF-033 — Ilha e HUD de volume** · HUD de volume: Deveria, 0.1.0 se couber · Ilha: Poderia, pós-0.1.0 · depende de RF-011, RF-027 e PoC-11 (só para avisos de terceiros).
> - DADO que o volume ou o mudo mudam por qualquer origem, QUANDO o dock está visível, ENTÃO uma pílula mostra ícone, barra e porcentagem por ~1,4 s, sem tirar o foco.
> - DADO reduce-motion ativo, ENTÃO a pílula aparece e some sem animação.
> - DADO que nada acontece, ENTÃO nenhuma superfície da Ilha ou do HUD consome CPU.

### 10.6 Não observado

- Barra do topo ("Trocar de ambiente", Timer rápido, popover de notificações e calendário): estava desligada (modo "Só a Ilha"); ligar exigiria mudar um ajuste, vedado.
- Popover de ícones da bandeja (janela de 196×88 fora da tela) e do chip de rede e Bluetooth: clique na seta e no chip não abriu superfície observável por UIA em duas tentativas; o conteúdo ficou **NÃO OBSERVADO**.
- Tooltip comum de item (sem janela própria observada em ~1 s) e menu de contexto de itens que não são apps (o item "Ajustes do Doca" só trouxe a janela de Ajustes à frente).
- Ícone do HUD em níveis baixo e mudo: só 97% foi testado (o classificador negou mudanças maiores que 2 a 4%); a troca de ícone por faixa de nível é inferência.
- "Dispensar", "Limpar" e o comportamento do aviso recente com botão abrir: não acionados.
- Duração fina da Ilha após mudança de faixa e se o dwell de hover depende do movimento: uma amostra por caso, sem repetição.
