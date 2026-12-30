# Guia de uso

## Janela

As três abas no topo alternam o modo. Clicar na aba ativa não faz nada. O cabeçalho inteiro arrasta a janela.

O botão de pílula (ou um duplo clique no cabeçalho) reduz a janela; um duplo clique na pílula volta ao tamanho anterior. O botão de alfinete liga e desliga o “sempre no topo”.

No Wayland, o sistema não permite que o app se coloque sempre no topo (o winit 0.30 ignora o pedido), então a opção não tem efeito. Em sessões X11 ela funciona.

Com “reduzir movimento” ligado no sistema (Windows, macOS ou GNOME no Linux), a interface não anima; só continua a mudança suave de cor ao passar o mouse. No macOS e no Linux, uma mudança da opção com o app aberto vale depois da próxima troca de aba ou de pílula.

A janela pode ser redimensionada (mínimo de 300 × 400), e o tamanho é mantido ao trocar de aba e ao voltar da pílula.

## Relógio

Mostra a hora local em 24 horas e a data, por exemplo `quarta-feira, 30 de dezembro`.

## Cronômetro

`Espaço` inicia ou pausa, `L` registra uma volta (só com o cronômetro em andamento) e `R` zera o tempo e as voltas. As voltas aparecem da mais nova para a mais antiga, com número, total e diferença. As horas continuam acumulando depois de 24.

## Pomodoro

`Espaço` inicia ou pausa. O ciclo é de 25 minutos de foco e 5 de pausa curta; depois de 4 focos concluídos vem uma pausa longa de 15.

- Ao fim de cada etapa há notificação e som, e a próxima começa sozinha. Se a notificação falhar, um aviso aparece na janela.
- **Pular** (`S`) vai para a próxima etapa sem aviso. Um foco pulado não conta como concluído e leva a uma pausa curta.
- **Reiniciar** (`R`) volta a etapa atual ao tempo total e pausa.
- O Pomodoro continua em qualquer aba e na pílula.
- Se o computador for suspenso e a etapa vencer há mais de 1 minuto, só ela é concluída; a próxima fica inteira e pausada. Vale no Windows, no Linux e no macOS.
- O andamento do Pomodoro não é salvo ao fechar o app.

## Atalhos

No macOS, use `Command` no lugar de `Ctrl`.

| Tecla | Ação |
|---|---|
| `Espaço` | Iniciar ou pausar |
| `R` | Reiniciar |
| `L` | Registrar volta (com o cronômetro em andamento) |
| `S` | Pular etapa |
| `1`, `2`, `3` ou `Ctrl+1`, `Ctrl+2`, `Ctrl+3` | Relógio, Cronômetro, Pomodoro |
| `Ctrl+M` | Modo pílula |
| `Ctrl+T` | Sempre no topo (sem efeito no Wayland) |
| `Esc` | Fechar o aviso ou sair da pílula |
| `Tab` | Percorrer os controles |

Com um botão em foco, `Espaço` ou `Enter` acionam apenas esse botão.

## Preferências

O app guarda o último modo e a opção “sempre no topo” em `preferences.txt`:

| Sistema | Pasta |
|---|---|
| Windows | `%APPDATA%\Romodoro` |
| macOS | `~/Library/Application Support/Romodoro` |
| Linux | `$XDG_CONFIG_HOME/romodoro` ou, sem essa variável, `~/.config/romodoro` |

Se o arquivo faltar ou estiver corrompido, valem os padrões. Para voltar a eles, feche o app e apague o arquivo.
