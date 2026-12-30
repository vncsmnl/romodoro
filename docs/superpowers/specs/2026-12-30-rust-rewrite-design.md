# Romodoro em Rust: especificação e lista de aceite

Branch `rust-rewrite`. Este documento decide; quem implementa ou audita não reabre estas decisões sem evidência nova.

## Decisões

- **Pilha:** Rust 2024 + Slint 1.19, winit, **somente** renderizador por software. Protótipo medido: exe de 7 MB, 30 MB de working set, 5 MB privados. O app .NET (artefato de 2026-09-19, win-x64): 150 MB e 131 MB. FemtoVG usou 142 MB e foi descartado.
- Sem runtime async, sem `rodio`, sem framework extra. Cada dependência nova precisa de motivo.
- Interface em pt-BR. Tema escuro, destaque coral `#FF6661`, fundo `#131416`, superfície `#1B1C1F`, borda `#383B40`, texto `#F0F0F2`/`#9699A3`, fonte Inter (PRODUCT.md).
- `AppId` do Inno e identificadores WinGet/AUMID (`vncsmnl.Romodoro`) não mudam.

## Regras de comportamento

- **Relógio:** `HH:MM:SS` local, 24 h; data `quarta-feira, 30 de dezembro`.
- **Cronômetro:** horas totais, sem voltar a zero em 24 h. Voltas da mais nova para a mais antiga, com número, total e diferença. Texto de estado: `Pronto`, `Em andamento`, `Pausado`. Volta só é registrada com o cronômetro em andamento.
- **Pomodoro:** foco 25, pausa curta 5, pausa longa 15 após cada 4 focos **concluídos**. Contagem arredonda para cima: só mostra `00:00` quando acabou.
- **Conclusão natural:** próxima etapa inicia sozinha, contada a partir do instante em que a anterior terminou (sem deriva).
- **Atraso maior que 60 s** (suspensão do computador): conclui só a etapa vencida; a próxima fica inteira e **pausada**. Não simula ciclos que a pessoa não fez. Vale no Windows, no Linux e no macOS.
- **Pular:** não conta como foco concluído; foco pulado leva sempre a pausa curta; pausa pulada leva a foco; a próxima inicia sozinha, mesmo se estava pausado. Sem notificação nem som, pois foi a pessoa que pediu.
- **Reiniciar:** volta a etapa atual ao total e pausa.
- O Pomodoro avança e avisa em **qualquer** aba e na pílula.
- Conclusão: notificação do sistema + som + banner no app quando a notificação falhar.
- Clicar na aba ativa não faz nada. Um só tamanho para os três modos (320×420, mínimo 300×400); tamanho ajustado à mão sobrevive a troca de aba e à pílula.
- Preferências persistidas: último modo, sempre no topo. Arquivo ausente ou corrompido = padrões, sem erro. O Pomodoro em andamento não é persistido.
- No Wayland o sistema não permite que o app se coloque sempre no topo (winit 0.30 ignora o pedido): a opção não tem efeito lá.
- Teclado: `Espaço` inicia/pausa, `R` reinicia, `L` volta, `S` pula, `1/2/3` ou `Ctrl+1/2/3` abas (sem `Ctrl` porque outro programa pode reservar a combinação no sistema; não há campo de texto), `Ctrl+M` pílula, `Ctrl+T` topo, `Esc` fecha o banner ou sai da pílula. Tab percorre os controles com foco visível; `Espaço`/`Enter` num botão focado aciona **só** o botão.

## Contrato da interface

`ui/app.slint` exporta `AppWindow`, `App` (global), `Mode`, `Stage`, `Lap` exatamente como no esqueleto do commit. Mudou o contrato? Avise o coordenador.

**Morfose da pílula** (não redimensionar a janela do SO a cada quadro):
- Encolher: Rust põe `morphing=true` e `pill=true`; o cartão anima dentro da janela transparente; após 260 ms Rust reduz a janela e põe `morphing=false`.
- Expandir: Rust aumenta a janela primeiro, põe `morphing=true` e `pill=false`; o cartão cresce; ao fim `morphing=false`.
- O cartão só anima tamanho com `morphing=true`, para não atrasar o redimensionamento manual. Mínimos da janela relaxam com `pill || morphing`. Canto superior esquerdo fixo. Reversão no meio da animação funciona.

## Movimento

O renderizador por software **não** suporta `transform-*`: animar x/y, width/height, font-size, opacity, border-radius, cor e ângulo do arco. Nada de animação infinita: parado, só um redesenho por segundo. Durações até 300 ms, salvo a comemoração. Ações por teclado frequentes não animam entrada. O Slint zera animações com "reduzir movimento" do sistema; confirmar, e animação dirigida por Rust precisa respeitar também. Vale nos três sistemas (no Linux, a configuração do GNOME). A mudança suave de cor ao passar o mouse continua. No macOS e no Linux a preferência é lida em segundo plano na abertura (reduzido até responder; falha = não reduzido) e relida ao trocar de modo ou alternar a pílula, no máximo uma vez a cada 10 s, sem consulta periódica.

| Princípio | Onde |
|---|---|
| Exagero | Só na conclusão natural: anel engrossa e passa do ponto antes de assentar |
| Stagger | Entrada do conteúdo ao trocar de modo (30–50 ms entre itens); nova volta |
| Efeito elástico | `spring` no indicador de aba e na soltura do botão principal |
| Limiar de Doherty | Resposta visual imediata ao toque; tudo termina abaixo de 400 ms |
| Antecipação | Botão principal comprime ao pressionar; cartão contrai de leve antes da morfose |
| Continuidade | Indicador desliza entre abas; o tempo permanece visível na morfose; anel varre entre valores |
| Von Restorff | Um único elemento coral preenchido por tela: a ação principal |
| Ação secundária | Marcador do ciclo preenche e o rótulo da etapa troca durante a conclusão |
| Frequência de uso | Ação principal no centro, `Espaço`, abre no último modo |
| Lei de Fitts | Principal ≥ 64 px, demais alvos ≥ 40 px, cabeçalho inteiro arrasta |

Dígitos em células de largura fixa. Anel em 100% é círculo completo com ramo explícito (arco com início = fim desaparece).

## Entrega

- O instalador x86 mantém `ArchitecturesInstallIn64BitMode=x64compatible arm64`, como até a 0.4.0, para atualizar sobre a instalação existente.
- A publicação exige manifesto WinGet validado.
- MSVC com `+crt-static`. Instalador por arquitetura com `ArchitecturesAllowed` próprio, sem bootstrap .NET, e `[InstallDelete]` para arquivos da versão Avalonia. WinGet sem dependência do .NET.
- Linux e macOS em `tar.gz` com bit de execução verificado no CI. macOS como `Romodoro.app`.
- CI: lint e testes por SO em paralelo, cache, cancelamento de execuções antigas; LTO gordo só no release. Release aceita `workflow_dispatch` sem publicar.
- Tag diferente da versão do `Cargo.toml` falha.

## Lista de aceite

Estado em 30/12/2026: `corrigido` (com evidência), `sem objeto` (motivo) ou `rejeitado` (motivo).

| # | Achado | Estado | Evidência |
|---|---|---|---|
| 1 | "Pular etapa" não faz nada | corrigido | `skip_while_running_starts_the_next_stage_without_notifying` (tests/regressoes.rs); botão e tecla `S` conferidos na janela |
| 2 | Foco pulado contaria como concluído | corrigido | `skipped_focuses_never_reach_the_long_break` (tests/regressoes.rs) |
| 3 | Pomodoro para fora da aba | corrigido | `stage_ends_and_notifies_from_another_tab_and_from_the_pill` (tests/regressoes.rs); conferido na janela com etapa curta |
| 4 | Tempo excedente descartado / etapas vencidas | corrigido | `next_stage_counts_from_the_end_of_the_previous_one_when_59s_late`, `..._61s_late`, `hours_of_delay_conclude_only_the_expired_stage`. Suspensão real não testada |
| 5 | Aviso alternativo nunca aparece | corrigido | Falha do aviso chega ao banner: `failure_is_reported_once` (src/platform/mod.rs), que cobre só a plataforma; a ligação ao banner é `src/app.rs` (`Effect::Notify`) e `ui/app.slint` (`Banner`). No Windows, falha informada depois de 1 s não chega |
| 6 | Falha do processo de notificação ignorada | corrigido | `nonzero_exit`, `missing_program`, `timeout_kills_the_child` (src/platform/process.rs) |
| 7 | Sem som em Linux e macOS | corrigido | `sound()` em src/platform/unix.rs (`afplay`, `canberra-gtk-play`, `paplay`). Som não ouvido nesses sistemas |
| 8 | `msg *` atinge todas as sessões e falta no Windows Home | corrigido | `msg` removido; toast nativo em src/platform/windows.rs, aceito pelo Windows 11 no teste manual `real_toast` |
| 9 | Beep trava a interface | corrigido | Som e aviso em threads próprias (src/platform/mod.rs) |
| 10 | Exceção em notificação poderia derrubar o app | corrigido | Falhas viram `false`; thread recusada não derruba: `value_comes_back_when_the_thread_cannot_be_created` |
| 11 | Anel some em 100% | corrigido | Ramo de círculo completo em ui/ring.slint; conferido na janela em 25:00 |
| 12 | Ícones play/pausa fixos | corrigido | Conferido na janela: ícone muda entre iniciar e pausar |
| 13 | Texto "Em andamento" fixo | corrigido | `stopwatch_state_text_follows_the_stopwatch` (tests/regressoes.rs) |
| 14 | Cronômetro volta a zero em 24 h | corrigido | `stopwatch_keeps_counting_hours_past_a_day` (tests/regressoes.rs) |
| 15 | `00:00` antes de acabar | corrigido | `countdown_rounds_up_and_shows_zero_only_at_the_end` (tests/regressoes.rs) |
| 16 | Lista de voltas recriada a cada volta | corrigido | `each_lap_is_a_single_insertion_with_number_total_and_delta` e `laps_are_inserted_at_the_top_of_the_same_model` (src/app.rs) |
| 17 | Tamanho da janela perdido em aba/pílula | corrigido | `pill_shrinks_after_the_animation_and_expands_back_to_the_manual_size`; conferido na janela com 520×640 |
| 18 | Pílula redimensionável pelo SO | corrigido | `resize-border-width: 0` na pílula (ui/app.slint); puxar a borda não a redimensiona |
| 19 | Arrastar e clique duplo competem | corrigido | Conferido com mouse real: arrastar move, clique duplo alterna, no cabeçalho e na pílula |
| 20 | Pílula sem teclado e sem nome acessível | corrigido | Pílula com foco visível, `Espaço`, `Enter` e nome acessível (ui/app.slint). Narrador não testado |
| 21 | Instalador aceita arquitetura errada | corrigido | `ArchitecturesAllowed` por pacote (installer/Romodoro.iss), Verify-Installer.ps1 confere `ArchitecturesAllowed` e `ArchitecturesInstallIn64BitMode` no ramo de cada arquitetura. Instalação real só no GitHub Actions |
| 22 | Prévia do .NET 10 aceita como runtime | sem objeto | Não há mais runtime a instalar |
| 23 | Código 3010 tratado como falha | sem objeto | Não há mais runtime a instalar |
| 24 | Hash oficial do runtime não conferido | sem objeto | Não há mais runtime a baixar |
| 25 | Pacotes Linux/macOS sem bit de execução | corrigido | build/package-unix.sh extrai o pacote e confere o bit. Pacote macOS só no GitHub Actions |
| 26 | WinGet: texto pt no en-US, sem versão mínima, sem AppsAndFeatures | corrigido | packaging/winget e build/tests/New-WinGetManifest.Tests.ps1; `winget validate` aceita |
| 27 | WinGet: separador `\` no caminho do script | sem objeto | O arquivo da 0.4.0 foi gerado certo no Ubuntu; os caminhos agora usam `Join-Path` e o teste roda nos dois sistemas |
| 28 | Teste WinGet não compara hashes | corrigido | O teste usa conteúdo diferente por arquitetura e compara cada hash |
| 29 | Testes PowerShell fora do CI; manifesto não validado | corrigido | Job `packaging` no CI; build/Confirm-WinGetManifest.ps1 barra o release |
| 30 | Verificação do instalador usa binário fictício | corrigido | Verify-Installer.ps1 instala, atualiza e desinstala o instalador real; roda só no GitHub Actions |
| 31 | Notificador real sem testes; view models sem testes | corrigido | Testes em src/platform, `tests/` e paridade com o C# (tests/paridade.rs) |
| 32 | Código e recursos sem uso; SVG corrompido; PNG de 379 KB para 22 px | corrigido | Código C# e recursos antigos removidos; logotipo com 2,2 KB |
| 33 | Documentação desatualizada | corrigido | README, PRODUCT, CHANGELOG e docs/ reescritos |
| 34 | Estilo e avisos não barram o CI | corrigido | Jobs de formatação e `clippy -D warnings` no CI |
| 35 | Licença ausente / "Proprietary" no WinGet | decisão do dono | O repositório segue sem licença e o WinGet declara `Proprietary` |
| 36 | Tamanho e memória excessivos | corrigido | Windows x64: 8,8 MB; 25 MB em uso e 5 MB privados, contra 150 MB e 131 MB. Linux x64: 12,6 MB. macOS não medido |
