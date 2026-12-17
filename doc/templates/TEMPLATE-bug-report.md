# Bug: <resumo em uma linha>

> Remova dado pessoal (nome de usuário, caminhos com nome, títulos de janela, capturas com conteúdo
> privado) antes de anexar logs ou imagens. O app não envia nada para fora; anexar é decisão de quem reporta.
> Vulnerabilidade de segurança **não** vai aqui: siga [SECURITY.md](../../SECURITY.md).

| Campo | Valor |
|---|---|
| **Severidade** | Crítica (crash, barra nativa oculta sem restauração, perda de config) · Alta · Média · Baixa |
| **Data** | <DD/mmm/AAAA> |
| **Requisito afetado** | <RF-NNN / RNF-NNN, se souber> |

## Resumo

<O que acontece, em duas frases.>

## Passos para reproduzir

1. <...>
2. <...>
3. <...>

## Esperado × obtido

| Esperado | Obtido |
|---|---|
| | |

## Ambiente

| Item | Valor |
|---|---|
| Versão do WinMcDock | <versão e commit, ou "build local"> |
| Plataforma e build | <Windows 11 build NNNNN · ou distro + compositor (KDE Plasma/GNOME) + X11/Wayland> |
| DPI / escala | <por monitor> |
| Monitores | <quantidade, primário, disposição, coordenadas negativas?> |
| Taxa de atualização | <Hz> |
| Renderizador | <FemtoVG · Skia · software> |
| Tema / estilo de ícone | <...> |
| Apps envolvidos | <nome e versão do app que reage mal, se houver> |
| Outros | <Explorer reiniciado? suspensão? modo de energia? antivírus?> |

## Logs

| Plataforma | Caminho padrão |
|---|---|
| Windows | `%LOCALAPPDATA%\WinMcDock\logs\` |
| Linux | `$XDG_STATE_HOME/winmcdock/logs/` |

<Trecho relevante do log, sem dado pessoal. Config relevante: `%APPDATA%\WinMcDock\config.json` (Windows) ou
`$XDG_CONFIG_HOME/winmcdock/config.json` (Linux), com o que for pessoal removido.>

## Frequência

<Sempre · às vezes (N de M tentativas) · uma vez. Em que condição piora.>

## Recuperação

<Como voltou ao normal: reiniciar o app, apagar cache, restaurar `config.json.bak`. O sistema ficou sem
barra nativa? Restaurou sozinho?>

## Hipótese (opcional)

<Suspeita de causa, marcada como hipótese, com o que a sustenta. Não substitui a reprodução.>
