# Temas da Dock — spec

> Criado: 17/dez/2026 · Autor: Claude (Opus) · Status: **implementada** (aguarda o teste do mantenedor no PC)
> Origem: pedido do mantenedor, 17/dez/2026: "eu quero esses estilos de temas tbm", mostrando a galeria
> "Aparência → Tema" de uma Dock de terceiros (cartões com papel de parede e mini Dock, seção "Especiais"
> e "Personalizar este tema").
> Requisitos: [PRD](../PRD.md) `RF-037` · Decisões relacionadas: ADR-007, ADR-010, ADR-022 · PoCs: nenhuma
> Fase/milestone: a definir

Uma galeria de temas próprios da Dock na página Aparência: cada cartão mostra o material real da Dock
sobre um papel de parede pequeno. Escolher um cartão muda a Dock na hora. Abaixo, "Personalizar este
tema" ajusta destaque, fundo, opacidade, borda, brilho, cantos e indicador, com "Restaurar". Nomes,
cores e valores são do WinMcDock; nada foi copiado da Dock de referência.

---

## 0. Constituição

| Regra fixa | Respeita? | Nota |
|---|---|---|
| Nativa, sem web runtime; nenhuma tecnologia proibida | sim | tiny-skia e Slint, já adotados |
| `cfg`/`unsafe` só em `platform/` | sim | tudo em `config/` e `presentation/` |
| `core` sem SO nem UI | sim | `core` intocado |
| Sem API não documentada | sim | só desenho próprio |
| Sem admin, injeção ou telemetria | sim | |
| Renderização sob demanda (ADR-007) | sim | o tema só muda tokens; brilho é desenhado no mesmo quadro, sem timer |
| Capacidades e fallback | sim | sem capacidade nova; alto contraste do Windows continua sobrepondo tudo (ADR-022) |
| Dependência nova com ADR | sim | nenhuma dependência nova |
| Rastreia o PRD | sim | `RF-037` novo nesta entrega |

### 0.1 Diagramas

Wireframe em §7.1, estado em §9.1 e fluxo em §11.1. Sequência: N/A, porque não há thread nem
mensagem nova. A troca de tema segue o caminho de qualquer ajuste do Control Center
(`Settings.changed` → `UiState::apply` → `on_change` → `tokens_for` → repintura).

## 1. O problema, na tela

Hoje a Dock tem quatro materiais (Vidro moderno, Vidro fosco, Mínimo, Sólido), sempre na cor do
tema claro ou escuro (`presentation/tokens/mod.rs`). Não há como dar a ela uma personalidade (marinho,
creme, laranja, neon) sem escolher um tom chapado em "Cor do fundo".

## 2. Objetivo e não-objetivos

**Objetivo:** oito temas nomeados (seis regulares e dois "Especiais"), escolhidos numa galeria com
prévia real, mais ajustes por cima de qualquer tema, com retorno ao padrão.

**Não-objetivos:**
- Editor de tema livre (cor por cor, gradiente próprio): fica para depois do uso real.
- Ajustes por tema (cada tema lembra os seus): os ajustes são globais (§12).
- Temas sazonais que trocam sozinhos pela data: o mantenedor não pediu.
- Mudar dimensões: só a espessura da borda varia (1 a 2 DIP).
- Estrelas ou textura no tema Solstício: o material é um gradiente; textura fica para depois.

## 3. Rastreabilidade

| Origem | Referência |
|---|---|
| Pedido | mantenedor, 17/dez/2026 |
| Requisitos | `RF-037` ([PRD](../PRD.md)); contraste RNF-011 |
| Decisões | ADR-007 (sob demanda), ADR-010 (pintor na CPU), ADR-022 (alto contraste) |
| Visual | [DESIGN](../DESIGN.md) §10 (casa da tabela de temas), §5, §12 |

## 4. Plataformas

Só desenho próprio: igual em todo Windows suportado; no Linux, vale o mesmo pintor (Fase 7).

## 5. Requisitos funcionais

| # | Requisito | Prioridade |
|---|---|---|
| RF-037-01 | QUANDO o usuário escolher um cartão da galeria O SISTEMA DEVE redesenhar a Dock com aquele tema no próximo quadro | Deve |
| RF-037-02 | QUANDO o tema for "Padrão" O SISTEMA DEVE usar o material e o tema claro/escuro como antes | Deve |
| RF-037-03 | ENQUANTO um tema nomeado estiver ativo O SISTEMA DEVE manter o fundo e o contraste do próprio tema, seja qual for o tema claro/escuro da janela | Deve |
| RF-037-04 | QUANDO o usuário mudar destaque, fundo, opacidade, borda, brilho, cantos ou indicador O SISTEMA DEVE aplicar o ajuste por cima do tema atual | Deve |
| RF-037-05 | QUANDO o usuário clicar em "Restaurar" O SISTEMA DEVE voltar todos esses ajustes ao padrão, sem trocar o tema | Deve |
| RF-037-06 | O SISTEMA DEVE manter texto a 4,5:1 e glifos, pontos e destaque a 3:1 sobre qualquer papel de parede, em todo tema e ajuste | Deve |
| RF-037-07 | SE o alto contraste do Windows estiver ligado ENTÃO O SISTEMA DEVE ignorar gradiente, borda colorida e brilho do tema | Deve |
| RF-037-08 | QUANDO uma config antiga (sem tema) for lida O SISTEMA DEVE abrir no "Padrão", com o mesmo visual de antes | Deve |

Casos de borda: config sem campo ou com valor desconhecido → "Padrão" (leitura tolerante).
`border_glow: true` antigo → brilho ligado. Tema claro/escuro trocado em execução: só o "Padrão" muda.

## 6. Requisitos não funcionais

| Categoria | Requisito | Verificação |
|---|---|---|
| CPU/quadros | brilho = 4 preenchimentos de retângulo arredondado, sem desfoque; nada roda em repouso | revisão; `render_pngs_and_measure` |
| Clique | o halo não passa de `shadow_extent` (5 DIP), a margem que já existe | revisão do `material::halo` |
| Acessibilidade | contraste da RF-037-06 sobre 125 papéis de parede, 5 opacidades, fundos e destaques | `contrast_holds_over_any_wallpaper_at_every_opacity`, `backings_reach_contrast_in_the_painted_frame` |
| Memória | cartões desenhados uma vez ao abrir o Control Center (17 imagens de 112×64 DIP) | revisão |

## 7. Telas e estados

### 7.1 Wireframe

```text
Aparência
├─ Tema ............................ [Escuro][Claro][Sistema]
├─ Tema da Dock
│   [Padrão ] [Orvalho] [Ardósia] [Lume ]   ← cartão = papel de parede + mini Dock real
│   [Âmbar  ] [Linho  ] [Névoa  ]            selecionado = contorno na cor de destaque
│   Especiais
│   [Crepúsculo] [Solstício]
│   <descrição do tema escolhido>
├─ Personalizar este tema
│   Cor de destaque ( Do tema · Azul · Verde-água · Violeta · Rosa · Laranja )
│   Cor do fundo · Opacidade · Borda [on] · Brilho [off]
│   Formato dos cantos · Raio dos cantos · Indicador de app aberto
│   Restaurar este tema ................ [Restaurar]
└─ Material (só para o Padrão; desabilitado nos outros temas)
```

## 8. Arquitetura

- `config::Appearance`: `dock_theme: DockTheme` (padrão `standard`), `border: Option<bool>` e
  `glow: Option<bool>`, onde `None` = escolha do tema. `accent`, `background`, `opacity` e os cantos já
  existiam e viram os ajustes. O indicador continua em `config.indicators`.
- `presentation/tokens/themes.rs`: `ThemeSpec` (fundo, preenchimento com 2 paradas e direção, borda
  com cor e espessura, brilho, destaque, ladrilhos e papel de parede do cartão). `ThemeSpec::preset`
  reproduz os quatro materiais; `ThemeSpec::of` escolhe pelo tema.
- `DockTokens::for_theme` monta a paleta a partir do `ThemeSpec`, aplica os ajustes e roda
  `contrast::adapt`. Nenhuma chamada mudou: Dock, prévia do Control Center e cópias em outros
  monitores herdam o tema sem tocar em `application/shell`.
- O brilho mora em `palette.shadow`, desenhado centrado (`tokens.glow`). Por isso o alto contraste,
  que zera a sombra, também apaga o brilho.
- `dock_painter/material.rs`: halo, preenchimento e borda, usados pelo quadro da Dock e por
  `paint_theme_card` (cartão da galeria, sem fontes).

## 9. Persistência

Três campos novos em `appearance`, sem mudar `schema_version`: os campos que faltam recebem o
padrão, e valor inválido também vira padrão. `border_glow` passa a ser só leitura e nunca é gravado.

### 9.1 Estado

```mermaid
stateDiagram-v2
    [*] --> Padrao: config antiga ou nova
    Padrao --> Nomeado: escolhe cartão
    Nomeado --> Nomeado: escolhe outro cartão
    Nomeado --> Padrao: escolhe Padrão
    state Ajustes {
        TemaPuro --> ComAjuste: muda destaque, fundo, opacidade, borda, brilho, cantos ou indicador
        ComAjuste --> TemaPuro: Restaurar
    }
```

## 10. Contrato interno

`DockTokens::for_theme(theme, preset, &Appearance)` continua sendo a única entrada; `ThemeSpec::of`
e `paint_theme_card(&DockTokens, wall, scale) -> Option<RgbaImage>` são novos e públicos em
`presentation`.

## 11. Fluxo ponta a ponta

### 11.1 Fluxograma

```mermaid
flowchart TD
    A[Abre Aparência] --> B[Galeria com cartões reais]
    B --> C{Escolhe cartão}
    C -->|Padrão| D[Material + tema claro/escuro]
    C -->|Nomeado| E[Cores e fundo do tema]
    D --> F[Personalizar este tema]
    E --> F
    F -->|ajusta| G[Dock e prévia redesenham]
    F -->|Restaurar| H[Ajustes voltam ao padrão; tema mantido]
```

## 12. Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| O tema **substitui** o par Material + Tema | O tema claro/escuro colore também o Control Center e o "Padrão" precisa dele. Substituir exigiria migração e mataria os quatro materiais |
| O tema fica **acima** do par (escolhido) | "Padrão" = comportamento antigo; config antiga abre igual, sem migração |
| Ajustes por tema | Exige um mapa persistido por tema; sem pedido para isso. Ajustes globais e um "Restaurar" resolvem o caso comum |
| Tema define os cantos | Os cantos já são ajuste do usuário (cápsula ou 20–24 DIP). Um terceiro estado "do tema" só confundiria |
| Cartões em mock de Slint | O cartão desenhado pelo pintor real mostra exatamente o material da Dock |
| Brilho por desfoque | Custo por quadro; as quatro camadas da sombra já dão o degradê |

## 13. Riscos

- Brilho e neon contrariam o "sem brilho que atrapalhe" do DESIGN §16. Por isso o brilho fica só nos
  Especiais por padrão e é opt-in nos demais.
- Mover "Indicador de app aberto" de Janelas para Aparência pode desorientar quem já o usava. A
  pesquisa do Control Center aponta para a nova página.

## 14. Critérios de aceite

- DADO qualquer tema, QUANDO escolhido, ENTÃO a Dock e a prévia mudam na hora (RF-037-01).
- DADO um tema e qualquer ajuste, QUANDO desenhado sobre branco, azul ou preto, ENTÃO o texto do relógio
  fica a ≥ 4,5:1 e os glifos a ≥ 3:1 (testes do §6).
- DADO uma config de antes dos temas, QUANDO lida, ENTÃO abre no "Padrão" com o mesmo visual
  (`config_from_before_dock_themes_loads_as_standard`).
- DADO ajustes feitos, QUANDO "Restaurar", ENTÃO tudo volta ao padrão e o tema fica
  (`theme_and_overrides_round_trip_and_restore`).

## 15. Rollout

Entra desligado por padrão: o tema inicial é o "Padrão". Para voltar atrás, basta escolher "Padrão" e
"Restaurar".

## 16. Impacto na documentação

DESIGN §10 (tabela de temas), §16 (exceção do brilho) · PRD `RF-037` · CHANGELOG.

## 17. Decisões em aberto

- `[PRECISA ESCLARECER: os nomes Orvalho, Ardósia, Lume, Âmbar, Linho, Névoa, Crepúsculo e Solstício ficam, ou o mantenedor prefere outros?]`
- `[PRECISA ESCLARECER: o Solstício deve ganhar estrelas desenhadas no material (hoje é só gradiente + borda e brilho dourados)?]`
- `[PRECISA ESCLARECER: escolher um cartão deve limpar a "Cor do fundo" salva? Hoje o tom escolhido continua por cima e o tema aparece chapado, diferente do cartão.]`
