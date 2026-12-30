# Arquitetura

Um único crate Rust (edição 2024), com interface em Slint 1.19 sobre winit e renderização por software. Não há runtime assíncrono.

## Partes

| Caminho | Responsabilidade |
|---|---|
| `src/main.rs`, `src/lib.rs` | Ponto de entrada e módulos gerados pelo Slint |
| `src/app.rs` | Liga a lógica à interface |
| `src/core/` | Lógica dos modos, sem interface nem sistema operacional |
| `src/platform/` | Notificação, som e identidade do app no sistema |
| `src/prefs.rs` | Preferências persistidas |
| `ui/app.slint` | Interface; compilada por `build.rs` |
| `assets/` | Fontes Inter (licença OFL) e ícones do app |

## Contrato com a interface

`ui/app.slint` exporta `AppWindow`, o global `App` e os tipos `Mode`, `Stage` e `Lap`. O Rust escreve as propriedades de `App`; a interface chama os callbacks.

## Desempenho

O renderizador por software não suporta `transform-*`, então as animações mudam posição, tamanho, opacidade, cor e ângulo do anel. Não há animação infinita: parado, o app redesenha uma vez por segundo.

A redução para pílula não redimensiona a janela do sistema a cada quadro: o cartão anima dentro da janela transparente, e a janela muda de tamanho uma vez, no começo ou no fim.

## O que fica no sistema (Windows)

Para mostrar notificações, o app grava a chave `HKCU\Software\Classes\AppUserModelId\vncsmnl.Romodoro` e o ícone `%LOCALAPPDATA%\Romodoro\toast-icon.png`. O desinstalador remove só esses dois itens; as preferências ficam.

O desinstalador roda como administrador. Se uma conta comum o elevar com a senha de outra conta, ele enxerga o `HKCU` e o `LOCALAPPDATA` da conta administradora, e os itens da pessoa permanecem.

## Limites por sistema

- No Wayland, o app não consegue se colocar sempre no topo: o winit 0.30 ignora o pedido.
- A suspensão do computador é tratada nos três sistemas: só a etapa vencida é concluída. Com atraso de até 60 s a próxima segue sozinha, contada do fim da anterior; acima disso fica inteira e pausada.
- O movimento reduzido segue a configuração do Windows, do macOS e do GNOME. No Windows a consulta é ao vivo. No macOS e no Linux ela roda em segundo plano na abertura e, depois, ao trocar de modo ou alternar a pílula (no máximo uma vez a cada 10 s); até a primeira resposta o movimento fica reduzido.

## Entrega

- No Windows, o CRT é estático (`.cargo/config.toml`). Não defina `RUSTFLAGS` ao gerar um release, pois isso substitui essa opção.
- O perfil de release usa LTO completo (`Cargo.toml`).
- `installer/` tem o roteiro do Inno Setup, `packaging/` os arquivos de cada sistema e `build/` os scripts.

A especificação da reescrita está em [`superpowers/specs`](superpowers/specs/2026-12-30-rust-rewrite-design.md).
