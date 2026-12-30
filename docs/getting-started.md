# Começar a usar

## Instalar

Baixe o pacote do seu sistema e siga o [README](../README.md#baixar).

## Primeiro uso

1. Abra o Romodoro. Na primeira vez ele mostra o Relógio; depois, o último modo usado.
2. Vá para o Pomodoro (`3` ou `Ctrl+3`).
3. Pressione `Espaço` para iniciar o foco de 25 minutos.
4. Pressione `Ctrl+T` para manter a janela sempre no topo (sem efeito no Wayland), ou `Ctrl+M` para reduzi-la à pílula.

## Rodar a partir do código

É preciso o Rust 1.95 ou posterior. No Linux, instale também as [dependências de sistema](../README.md#compilar).

```bash
cargo run
```

## Verificar antes de enviar

Os mesmos passos do CI:

```bash
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Os testes de empacotamento e release usam o PowerShell 7:

```powershell
./build/Invoke-Tests.ps1
```
