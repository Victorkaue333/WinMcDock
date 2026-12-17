# Política de Segurança — WinMcDock

O WinMcDock é uma Dock desktop nativa, local-first e offline-first, planejada para Windows 11 (primeiro) e Linux
(Fase 7). Roda com os privilégios do usuário e enxerga as janelas e os aplicativos dele; por isso todo relato de
segurança é tratado com prioridade.

Este arquivo diz **como reportar** uma vulnerabilidade e quais princípios de segurança e privacidade o produto
segue. Requisitos de segurança (RNF-008, RNF-009) ficam em [`doc/PRD.md`](doc/PRD.md); decisões em
[`doc/DECISIONS.md`](doc/DECISIONS.md).

> Última atualização: 16/dez/2026 · Mantenedor: Victor Kauê · Fase atual: 0 — Product Foundation

> **Status:** projeto em planejamento (Fase 0). Não existe código nem binário publicado; as regras abaixo são o
> **contrato de projeto** para quando houver implementação, não descrição de algo já entregue.
> WinMcDock não é produto oficial da Apple nem da Microsoft e não tem associação comercial com elas.

## Versões cobertas

Nenhuma versão foi publicada. A versão inicial planejada é `0.1.0` (SemVer).

| Versão/branch | Situação | Coberto |
|---|---|:---:|
| `main` | desenvolvimento; sem release | Sim, relatos sobre o repositório |
| Versões publicadas | nenhuma | não se aplica |
| Outras branches | trabalho em andamento | Não |

Depois da primeira release, a tabela passa a listar as versões com correção de segurança.

**No escopo:** o que está neste repositório — código, configuração de build e CI, documentação e o que o
projeto distribuir (instalador, ZIP, pacotes Linux).

## Como reportar

**Não abra issue, PR ou discussão pública** sobre uma vulnerabilidade, nem a comente em canal aberto.

- **Canal:** GitHub Private Vulnerability Reporting do repositório (aba *Security* → *Report a vulnerability*).
  `[PRECISA ESCLARECER: ativar o Private Vulnerability Reporting no GitHub do repositório?]`
- Enquanto o canal não estiver ativo, não publique o detalhe; entre em contato privado com o mantenedor
  pelo perfil do GitHub apenas para pedir um canal seguro, sem descrever a falha.

Inclua no relato:

1. O componente afetado (módulo, função, arquivo de configuração, artefato) e a versão/commit testado.
2. Sistema operacional, build, arquitetura e DPI/monitores quando relevantes.
3. Passos para reproduzir.
4. O impacto: o que um atacante consegue ver, alterar ou fazer.
5. Uma sugestão de correção, se tiver.

## O que acontece depois

Os prazos abaixo são **proposta**, sujeitos a aval do mantenedor; é um projeto mantido por uma pessoa.

| Etapa | Prazo proposto |
|---|---|
| Confirmação de recebimento | até 7 dias |
| Avaliação inicial e severidade | até 14 dias |
| Correção de severidade crítica ou alta | contenção imediata; correção assim que possível |
| Aviso de que foi corrigido | quando a correção estiver publicada |

Pedimos sigilo até a correção existir. Combinamos com você quando e como divulgar, com crédito se desejar.

## Regras para testar

- Teste só em máquina e conta suas.
- Não acesse, altere nem retenha dados de terceiros.
- Não use falha encontrada para ganhar acesso além do necessário para demonstrá-la.
- Não faça engenharia social, spam ou negação de serviço.
- Não distribua código de exploração antes da correção.

## Fora do escopo

- Falhas no Windows, no Explorer, no Linux ou em bibliotecas de terceiros: reporte ao fornecedor (avise-nos se
  afetar o WinMcDock).
- Achados de scanner automático sem prova de impacto.
- Ataque que exige já ter privilégio de administrador ou máquina comprometida.
- Alterações feitas por outro software com os mesmos privilégios do usuário.
- Negação de serviço volumétrica.

## Recompensa

Não há programa de bug bounty. O projeto é de código aberto sob licença MIT ([`LICENSE`](LICENSE)) e, como diz a
licença, é fornecido sem garantia.

---

## Princípios de segurança e privacidade do produto

O WinMcDock deve:

- Operar localmente, sem conta, cadastro ou autenticação.
- Não transmitir dados pessoais; nenhum dado sai da máquina.
- Não coletar telemetria por padrão.
- Não exigir privilégios administrativos para funções comuns.
- Não injetar código em processos de terceiros.
- Não modificar permanentemente componentes críticos do sistema.
- Não executar comandos vindos de configuração sem validação.
- Não encerrar processos de maneira indiscriminada.
- Não armazenar credenciais.
- Não comprometer a estabilidade do Explorer (nunca encerrar ou reiniciar o `explorer.exe`).

No Linux (Fase 7), adicionalmente: sem `root`/`sudo`, sem alterar arquivos do sistema, e uso de D-Bus apenas
em interfaces documentadas.

## Gerenciamento de dependências e auditoria

- `Cargo.lock` versionado; builds de release com `--locked` e toolchain fixada.
- Dependência nova exige registro em [`doc/STACK.md`](doc/STACK.md) e ADR sempre (toda dependência nova); verificar licença
  compatível com a distribuição MIT (Slint tem regra própria; ver ADR-003).
- `cargo-audit` e `cargo-deny` são candidatos a gate (a avaliar; ver [`doc/QUALITY.md`](doc/QUALITY.md)).
- Preferir poucas dependências, mantidas e auditáveis; nada de dependência para poucas linhas de código.

## Segurança de caminhos

- Canonicalizar todo caminho recebido antes de usar.
- Gravar só nos diretórios do aplicativo (config, cache de ícones, logs).
- Não seguir link simbólico ou junção para fora desses diretórios.
- Nunca montar caminho por concatenação de texto vindo de configuração sem validação.

## Validação de configuração

- A configuração é dado não confiável: validar schema, tipos, faixas e versão na leitura; corrompida → backup e
  valores padrão (RNF-016).
- **Nunca executar comando vindo da configuração sem validação.** Só são aceitos caminho de executável, atalho
  ou AppUserModelID válidos e existentes.
- Abertura de aplicativo via `ShellExecuteExW` com caminho e parâmetros separados, **sem concatenação em string de
  shell**.
- Gravação atômica: arquivo temporário no mesmo diretório, flush e substituição.

## Handles e FFI

- Todo recurso do sistema (handle, COM, GDI) é envolto em tipo RAII que libera no `Drop`.
- `unsafe` só em `platform/windows/` (RNF-012); cada bloco com comentário `// SAFETY:` explicando a invariante.
- Contratos de FFI explícitos; abstração segura por cima sempre que possível.
- COM inicializado por thread; nenhum objeto de UI tocado fora da thread dona.

## Recuperação após falhas

- Barra nativa (ADR-009, ADR-020 Proposta, PoC-12). A ocultação é opcional e desligada por padrão. Quando ligada:
  - o estado original (auto-hide) vai para um arquivo **antes** de qualquer mudança, e nunca é sobrescrito;
  - a restauração libera a AppBar (`ABM_REMOVE`), mostra a barra, devolve o auto-hide original e só termina depois de verificar o resultado;
  - ela roda na saída normal e ao desligar a opção (`Drop`), no panic (cleanup do hook) e em `WM_ENDSESSION`;
  - depois de `TaskbarCreated` (reinício do Explorer), o estado desejado é reaplicado.
- Encerramento forçado ou queda de energia: o processo não consegue reagir. A PoC-12 mediu que a faixa da AppBar é liberada pelo Explorer, mas a barra principal **fica oculta** até o próximo início da Dock (que repara pelo arquivo de estado) ou até `windock.exe --restore-taskbar`, que o desinstalador também chama. [PRECISA ESCLARECER: processo vigia para fechar essa janela? Ver ADR-020.]
- Nada é escrito no Explorer nem no registro dele: só as chamadas documentadas `SHAppBarMessage` e `ShowWindow` nas janelas da barra.
- Config corrompida: restaurar `config.json.bak` ou padrão, sem travar.
- Falha é registrada no log local; nunca engolida em silêncio.

## Privacidade dos logs

- Logs locais e rotativos, sem envio remoto (ADR-006).
- Nível `info` **não** registra títulos de janela nem conteúdo do usuário por padrão; informação sensível só em
  nível de depuração explícito e local.
- Sem dado pessoal desnecessário; caminhos longos de usuário reduzidos quando possível.
- O usuário sabe onde ficam os logs e pode apagá-los.

## Prevenção de vazamento de recursos

- Medição de handles, objetos GDI e memória nos testes de estabilidade ([`doc/QUALITY.md`](doc/QUALITY.md)).
- Cache de ícones com teto de memória (LRU) e invalidação.
- Encerramento ordenado: liberar hooks, janelas ocultas, threads e COM.

## Cadeia de distribuição

- Distribuição planejada pelo GitHub Releases (ADR-011): build a partir de tag SemVer, `Cargo.lock` e toolchain
  fixados, `--locked`, **SHA-256 publicado para cada artefato** (RNF-020).
- Release publicada como rascunho revisado pelo mantenedor antes de ir ao ar.
- Assinatura de código: `[PRECISA ESCLARECER: assinar binários? com qual certificado?]` Sem assinatura, antivírus
  e SmartScreen podem alertar; isso é risco conhecido.
- Verifique o SHA-256 do arquivo baixado antes de executar.

## Atualização pelo próprio app (ADR-019, Proposta)

O código existe, mas não está ligado à UI até o mantenedor aceitar o ADR-019.

- **Só por pedido do usuário.** O app verifica atualizações pelo botão "Verificar atualizações" ou pela opção "Verificar ao abrir", que vem desligada. O app nunca baixa nem instala nada sem o clique em "Atualizar". Essa é a única chamada de rede do app.
- **O que sai da máquina:** `GET` HTTPS para `api.github.com`, para `github.com` e para o host do redirecionamento de download do GitHub (`release-assets.githubusercontent.com`, medido em 16/dez/2026), com o User-Agent genérico `WinMcDock-Updater`. O GitHub recebe o IP, porque o HTTPS exige. O app não envia identificador, versão do Windows, nome de máquina nem telemetria.
- **Validações no app:**
  - só HTTPS na porta 443, com certificado validado pelo sistema (WinHTTP), sem seguir redirecionamento HTTPS → HTTP;
  - URL de asset só com o prefixo `https://github.com/Victorkaue333/WinMcDock/releases/download/`;
  - tetos de tamanho aplicados durante o download;
  - só versão estritamente maior, sem downgrade;
  - tamanho e SHA-256 (CNG) do exe conferidos com o `SHA256SUMS` da mesma release antes de qualquer troca.
- **Troca segura:** a troca acontece só na pasta do exe, sem administrador. Uma pasta sem permissão de escrita leva ao download manual. Toda falha volta à versão anterior.

| Ameaça | Situação | Mitigação |
|---|---|---|
| Conta do GitHub comprometida publica exe malicioso com `SHA256SUMS` coerente | **Não mitigada.** O SHA-256 dá integridade, não autenticidade | 2FA na conta, release em rascunho revisada (ADR-014) e confirmação do usuário. Futuro: assinatura Authenticode ou minisign com chave pública embutida, verificada antes da troca |
| MITM na rede ou proxy | Mitigada | TLS validado pelo sistema; sem HTTPS → HTTP. O prefixo de URL fixo vale só para o primeiro pedido, porque o GitHub redireciona o download para outro host HTTPS, e então o SHA-256 é a barreira |
| Resposta gigante ou maliciosa da API | Mitigada | Tetos de 1 MiB (JSON), 64 KiB (`SHA256SUMS`) e 64 MiB (exe); campos validados; link da página montado a partir da tag |
| Downgrade para versão vulnerável | Mitigada | Só versão SemVer estritamente maior; rascunho e pré-release ignorados |
| Download corrompido ou truncado | Mitigada | Tamanho e SHA-256 conferidos; arquivo parcial apagado |
| Troca interrompida (antivírus, disco cheio) | Mitigada | Rollback para `windock.old.exe`; erro `RollbackFailed` indica onde está a versão anterior |
| Pasta compartilhada gravável por outro usuário | Risco aceito | O app atualiza só a própria pasta, e o ZIP portátil vai para uma pasta do usuário |
