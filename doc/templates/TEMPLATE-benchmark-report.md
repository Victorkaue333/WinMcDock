# Benchmark <ID> — <o que foi medido>

> **Nunca preencha com valor estimado, lembrado ou "esperado".** Só entra número que saiu de uma medição
> feita para este relatório. Sem medição, a célula fica `não medido`. Meta não é resultado.
> Relatórios preenchidos ficam em `doc/benchmarks/<id>.md` (pasta futura). Metodologia geral em
> [`../QUALITY.md`](../QUALITY.md).

| Campo | Valor |
|---|---|
| **ID** | BM-<AAAAMMDD>-<n> |
| **Data da medição** | <DD/mmm/AAAA> |
| **Commit / versão** | <hash curto · versão do app · perfil release/debug> |
| **Quem mediu** | <pessoa ou agente> |
| **Objetivo / RNF** | <RNF-NNN e a meta que está sendo conferida> |

## 1. Ambiente

| Item | Valor |
|---|---|
| Sistema | <Windows 11 build NNNNN · ou distro + versão + compositor (KDE Plasma/GNOME/X11) + sessão> |
| CPU | <modelo, núcleos/threads> |
| GPU / driver | <modelo, versão do driver> |
| RAM | <GB> |
| Monitores | <quantidade, resolução> |
| DPI / escala | <por monitor> |
| Taxa de atualização | <Hz por monitor> |
| Energia | <tomada · bateria · modo de energia> |
| Outros | <antivírus, apps em segundo plano, temperatura/throttling observado> |

## 2. Configuração do app

| Item | Valor |
|---|---|
| Renderizador | <FemtoVG · Skia · Skia software · software> |
| Nº de apps na Dock | <N fixados + N em execução> |
| Tema | <Dark Glass · Light · ...> |
| Estilo de ícone | <Native · Rounded · Glass> |
| Blur / backdrop | <ligado/desligado/fallback> |
| Config relevante | <opções fora do padrão, ou "padrão"> |

## 3. Procedimento

| Item | Valor |
|---|---|
| Cenário | <repouso · hover com magnificação · abrir app · 72 h contínuas · ...> |
| Aquecimento | <duração antes de medir> |
| Duração da medição | <...> |
| Repetições | <N execuções; ordem; reinício entre elas?> |
| Passos | 1. <...> 2. <...> |

## 4. Ferramentas

| Medida | Ferramenta e versão | Contador / método |
|---|---|---|
| Memória | <ex.: Performance Monitor, Process Explorer> | <Working Set / Private Bytes> |
| CPU | | |
| GPU | | |
| Frames / FPS | | |
| Startup | | |
| Handles / GDI | | |

## 5. Resultados (somente medidos)

| Métrica | Unidade | Mediana | p95 | Mín | Máx | Amostras |
|---|---|---|---|---|---|---|
| <ex.: Working Set em repouso> | MB | | | | | |
| <ex.: CPU em repouso> | % de um núcleo | | | | | |

**Dados brutos:** `<caminho do CSV/log>` (não anexe dado pessoal).

## 6. Comparação com a meta

| Métrica | Meta (RNF) | Medido | Atende? |
|---|---|---|---|
| | <RNF-NNN: valor> | <mediana / p95> | sim · não · inconclusivo |

Baseline anterior: <ID do relatório anterior, ou "primeira medição">. Regressão: <sim/não e quanto>.

## 7. Conclusão

<O que os números dizem, em poucas linhas. Sem extrapolar para outro hardware, renderizador ou plataforma.>

## 8. Limitações

- <ex.: uma única máquina; sem bateria; sem monitor 144 Hz; amostra curta>
- <o que NÃO foi medido e fica pendente>
