# Romodoro

<!-- wikikit:front-door:start -->

Relógio, cronômetro e Pomodoro em uma janela compacta, que pode ficar sempre no topo (exceto no Wayland). Escrito em Rust com Slint, para Windows, Linux e macOS. Interface em português do Brasil.

## Baixar

Os pacotes estão na [página de releases](https://github.com/vncsmnl/romodoro/releases). Cada um acompanha um arquivo `.sha256`.

| Sistema | Arquivo |
|---|---|
| Windows 10 (1809) ou posterior | `Romodoro-win-x64-setup.exe`, `-x86-` ou `-arm64-` |
| Debian 12, Ubuntu 22.04 ou posteriores | `Romodoro-linux-x64.deb` ou `-arm64` |
| Fedora e openSUSE Leap 16 ou posterior | `Romodoro-linux-x64.rpm` ou `-arm64` |
| Outro Linux (glibc 2.35 ou posterior) | `Romodoro-linux-x64.tar.gz` ou `-arm64` |
| macOS 11 ou posterior | `Romodoro-macos-arm64.dmg` (Apple Silicon) ou `-x64` (Intel) |

**Windows.** Execute o instalador. Não é preciso instalar .NET nem outro runtime. O instalador não é assinado, então o SmartScreen pode pedir confirmação.

**Linux.** Na pasta do download, instale o pacote da sua distribuição. As dependências vêm junto:

```bash
sudo apt install ./Romodoro-linux-x64.deb                           # Debian e Ubuntu
sudo dnf install ./Romodoro-linux-x64.rpm                           # Fedora
sudo zypper install --allow-unsigned-rpm ./Romodoro-linux-x64.rpm   # openSUSE
```

Os pacotes não são assinados. O `.rpm` não serve para RHEL, AlmaLinux e Rocky 9, que têm uma glibc mais antiga.

Nas outras distribuições, extraia o `tar.gz` e copie o executável, o atalho e o ícone para o seu usuário:

```bash
tar -xzf Romodoro-linux-x64.tar.gz
cd Romodoro-linux-x64
install -Dm755 romodoro ~/.local/bin/romodoro
install -Dm644 romodoro.desktop ~/.local/share/applications/romodoro.desktop
install -Dm644 romodoro.png ~/.local/share/icons/hicolor/512x512/apps/romodoro.png
```

Com o `tar.gz`, as dependências ficam por sua conta: fontconfig, libxkbcommon e, no X11, também libxkbcommon-x11, libX11, libX11-xcb, libxcb, libXcursor e libXi. As notificações usam o `notify-send`; o som, `canberra-gtk-play` ou `paplay`.

**macOS.** Abra o `.dmg` e arraste o Romodoro para Aplicativos. O `tar.gz` traz o mesmo app. O app não é notarizado: na primeira vez, o sistema bloqueia a abertura. Libere em Ajustes do Sistema > Privacidade e Segurança > Abrir Mesmo Assim.

## Usar

- **Relógio:** hora e data locais.
- **Cronômetro:** tempo total e voltas.
- **Pomodoro:** 25 min de foco, 5 min de pausa curta e 15 min de pausa longa a cada 4 focos concluídos.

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

No macOS, `Command` substitui `Ctrl`. O [guia de uso](docs/how-to/use-timers.md) detalha cada modo.

## Compilar

É preciso o Rust 1.95 ou posterior. No Windows, use a toolchain MSVC; no macOS, as ferramentas de linha de comando do Xcode.

No Linux, instale antes as dependências de sistema (Debian e Ubuntu):

```bash
sudo apt-get install pkg-config libfontconfig-dev libxkbcommon-dev libxcb-shape0-dev libxcb-xfixes0-dev
```

```bash
cargo run
cargo test
```

Leia a [documentação](docs/index.md) para a arquitetura e o processo de release.

<!-- wikikit:front-door:end -->

## Tamanho e memória

Medido no Windows 11 x64, com a janela aberta:

| | Versão Rust | Versão .NET (artefato local de 19/09/2026) |
|---|---|---|
| Executável | cerca de 8,8 MB | precisa do runtime .NET à parte |
| Memória em uso | cerca de 25 MB | 150 MB |
| Memória privada | cerca de 5 MB | 131 MB |

## Licença

O código do Romodoro é distribuído sob a [licença MIT](LICENSE).

A interface usa o [Slint](https://slint.dev) sob a licença `LicenseRef-Slint-Royalty-free-2.0` e a fonte Inter sob a [SIL Open Font License](assets/fonts/OFL.txt).

<a href="https://slint.dev"><img src="docs/images/made-with-slint.png" alt="Made with Slint" width="160"></a>
