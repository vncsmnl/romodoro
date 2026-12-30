# Release

## Publicar

1. Confira a versão em `Cargo.toml` (e o `Cargo.lock` atualizado).
2. No `CHANGELOG.md`, mova o conteúdo de `## [Unreleased]` para `## [x.y.z] - AAAA-MM-DD`.
3. Faça o commit e envie.
4. Crie e envie a tag:

   ```bash
   git tag vx.y.z
   git push origin vx.y.z
   ```

A execução falha antes de compilar se a tag for diferente da versão do `Cargo.toml` ou se faltar a seção no `CHANGELOG.md`.

## Ensaiar

Em Actions, execute o workflow **Release** manualmente (`workflow_dispatch`). Ele faz tudo, menos publicar, e aceita as notas ainda em `[Unreleased]`. Os pacotes ficam como artefatos da execução.

## O que é gerado

Se o Inno Setup não estiver no executor, o workflow instala a versão 6.7.1 pelo Chocolatey.

| Pacote | Executor |
|---|---|
| Instalador Windows x64 e x86 | `windows-2025` |
| Instalador Windows arm64 | `windows-11-arm` |
| `tar.gz` Linux x64 e arm64 | `ubuntu-22.04`, `ubuntu-22.04-arm` |
| `tar.gz` macOS x64 e arm64 | `macos-15-intel`, `macos-15` |
| Manifestos WinGet (`.zip`) | `windows-2025` |

Cada pacote tem um `.sha256`. A execução falha se o executável passar de 10 MB no Windows ou 15 MB no Linux e no macOS, se o instalador não instalar, atualizar e desinstalar como esperado, ou se um pacote Unix perder o bit de execução.

## WinGet

O release valida os manifestos com `winget validate`, instalando o winget pelo módulo `Microsoft.WinGet.Client` se o executor não o tiver. Sem validação, a execução falha, também no ensaio manual.

O release anexa os manifestos. A publicação no catálogo público é um pull request separado em `microsoft/winget-pkgs`. Depois de aceito:

```powershell
winget install --id vncsmnl.Romodoro -e
```

## Atualização a partir da 0.4.0

Os três instaladores usam o mesmo `AppId`. O x86 mantém o modo 64 bits em Windows de 64 bits, como até a 0.4.0, para não criar uma segunda instalação.

O teste do instalador semeia os arquivos antigos e a chave de desinstalação da 0.4.0 e confere que continua havendo uma só instalação, na mesma pasta. Ele não executa o instalador antigo: a atualização sobre uma 0.4.0 real não é testada.

## Pendências

- **Licença:** o manifesto declara `Proprietary` porque o projeto ainda não tem licença. A escolha é do dono do repositório.
- **Ubuntu 22.04:** o GitHub interrompe temporariamente esses executores em 23/03, 30/03, 06/04 e 13/04/2027 e os remove em 17/04/2027 ([aviso](https://github.com/actions/runner-images/issues/14254)). Antes disso, compile o Linux em um contêiner 22.04 ou passe para o 24.04, o que aumenta a glibc mínima para 2.39.
- **Assinatura:** o instalador do Windows não é assinado e o app do macOS tem apenas assinatura ad hoc.
