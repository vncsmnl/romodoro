# Romodoro

<!-- impeccable:product-schema 1 -->

## Platform

adaptive

## Stack

Rust 2024 com Slint (backend winit, renderizador por software), voltado a desktop Windows, Linux e macOS.

## Users

Pessoas que desejam consultar a hora, medir atividades e organizar sessões de foco em uma janela compacta que possa permanecer sobre outros aplicativos.

## Product Purpose

Oferecer relógio, cronômetro e temporizador Pomodoro em uma única aplicação desktop leve. O produto é bem-sucedido quando os três modos podem ser usados continuamente sem tirar o usuário do fluxo de trabalho.

## Operating Context

O aplicativo funciona como uma janela desktop flutuante. O usuário alterna entre os três modos, controla temporizadores, reduz a janela a uma pílula e pode mantê-la sempre visível sobre outros aplicativos.

## Capabilities and Constraints

- Relógio e data atualizados em tempo real.
- Cronômetro com início, pausa, reinício e registro de voltas.
- Pomodoro com ciclos de 25 minutos de foco, 5 minutos de pausa curta e 15 minutos de pausa longa após quatro focos concluídos.
- Troca automática da etapa; pular uma etapa não conta como foco concluído.
- Notificação do sistema e som ao término de cada etapa, com aviso dentro do app quando a notificação falhar.
- Modo pílula e alternância de janela sempre no topo (sem efeito no Wayland, que não permite ao app pedir isso).
- Após suspensão do computador, conclui só a etapa vencida, nos três sistemas. Com atraso de até 60 s a próxima segue sozinha, contada do fim da anterior; acima disso fica inteira e pausada.
- Último modo e sempre no topo preservados entre execuções.
- Executável pequeno (até 10 MB no Windows e 15 MB no Linux e no macOS) e sem runtime para instalar.
- Parado, o app redesenha no máximo uma vez por segundo.

## Brand Commitments

O arquivo Figma “Tempo — Relógio, Cronômetro e Pomodoro” é a fonte de verdade visual. A interface deve preservar sua composição compacta, tema escuro, destaque coral (`#FF6661`), tipografia Inter e textos em português.

## Evidence on Hand

Frames do Figma para os três modos:

- Relógio: nó `2:8`.
- Pomodoro: nó `2:32`.
- Cronômetro: nó `2:64`.

A versão anterior, em Avalonia (até a 0.4.0), está no histórico do Git.

## Product Principles

- Permanecer compacto e legível enquanto outros aplicativos estão em uso.
- Dar acesso imediato às ações essenciais de cada modo.
- Preservar o estado do modo durante interações normais com a janela.
- Comportar-se de forma consistente nos três sistemas operacionais.
- Usar notificações e som para informar conclusões sem exigir atenção constante.

## Accessibility & Inclusion

Os controles devem ser acessíveis por teclado, possuir nomes acessíveis e foco visível, manter contraste compatível com a linguagem visual aprovada e respeitar a preferência de reduzir movimento do Windows, do macOS e do GNOME no Linux.
