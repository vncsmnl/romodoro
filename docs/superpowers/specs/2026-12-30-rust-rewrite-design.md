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

O renderizador por software **não** suporta `transform-*`: animar x/y, width/height, font-size, opacity, border-radius, cor e ângulo do arco. Nada de animação infinita: parado, só um redesenho por segundo. Durações até 300 ms, salvo a comemoração. Ações por teclado frequentes não animam entrada. O Slint zera animações com "reduzir movimento" do sistema; confirmar, e animação dirigida por Rust precisa respeitar também. Vale nos três sistemas (no Linux, a configuração do GNOME).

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

Estado final: `corrigido` (com evidência), `sem objeto` (motivo) ou `rejeitado` (motivo).

| # | Achado | Estado | Evidência |
|---|---|---|---|
| 1 | "Pular etapa" não faz nada | pendente | |
| 2 | Foco pulado contaria como concluído | pendente | |
| 3 | Pomodoro para fora da aba | pendente | |
| 4 | Tempo excedente descartado / etapas vencidas | pendente | |
| 5 | Aviso alternativo nunca aparece | pendente | |
| 6 | Falha do processo de notificação ignorada | pendente | |
| 7 | Sem som em Linux e macOS | pendente | |
| 8 | `msg *` atinge todas as sessões e falta no Windows Home | pendente | |
| 9 | Beep trava a interface | pendente | |
| 10 | Exceção em notificação poderia derrubar o app | pendente | |
| 11 | Anel some em 100% | pendente | |
| 12 | Ícones play/pausa fixos | pendente | |
| 13 | Texto "Em andamento" fixo | pendente | |
| 14 | Cronômetro volta a zero em 24 h | pendente | |
| 15 | `00:00` antes de acabar | pendente | |
| 16 | Lista de voltas recriada a cada volta | pendente | |
| 17 | Tamanho da janela perdido em aba/pílula | pendente | |
| 18 | Pílula redimensionável pelo SO | pendente | |
| 19 | Arrastar e clique duplo competem | pendente | |
| 20 | Pílula sem teclado e sem nome acessível | pendente | |
| 21 | Instalador aceita arquitetura errada | pendente | |
| 22 | Prévia do .NET 10 aceita como runtime | pendente | |
| 23 | Código 3010 tratado como falha | pendente | |
| 24 | Hash oficial do runtime não conferido | pendente | |
| 25 | Pacotes Linux/macOS sem bit de execução | pendente | |
| 26 | WinGet: texto pt no en-US, sem versão mínima, sem AppsAndFeatures | pendente | |
| 27 | WinGet: separador `\` no caminho do script | pendente | |
| 28 | Teste WinGet não compara hashes | pendente | |
| 29 | Testes PowerShell fora do CI; manifesto não validado | pendente | |
| 30 | Verificação do instalador usa binário fictício | pendente | |
| 31 | Notificador real sem testes; view models sem testes | pendente | |
| 32 | Código e recursos sem uso; SVG corrompido; PNG de 379 KB para 22 px | pendente | |
| 33 | Documentação desatualizada | pendente | |
| 34 | Estilo e avisos não barram o CI | pendente | |
| 35 | Licença ausente / "Proprietary" no WinGet | pendente | decisão do dono |
| 36 | Tamanho e memória excessivos | pendente | |
