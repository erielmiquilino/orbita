# Órbita

Seus comandos PowerShell a um atalho de distância. Pressione **Ctrl + Alt + Shift + F10**, pesquise pelo título ou por um trecho do comando e clique em **▶**. O Órbita abre uma aba na janela mais recente do Windows Terminal e volta para a bandeja. Se o terminal estiver fechado, uma janela será aberta.

**[Baixar a versão mais recente para Windows x64](https://github.com/erielmiquilino/orbita/releases/latest)**

<p align="center">
  <img src="docs/catalogo.png" alt="Catálogo do Órbita com busca e ações de editar, excluir e executar" width="760">
</p>

## Instalação

Na seção **Assets** da [última release](https://github.com/erielmiquilino/orbita/releases/latest), escolha uma opção.

| Download | Como usar |
| --- | --- |
| **`Orbita-…-setup.exe`** | Instale na sua conta e abra **Órbita** pelo menu Iniciar. Esta é a opção recomendada. |
| **`Orbita-…-portable.exe`** | Salve em uma pasta e execute. O app inicia recolhido na bandeja, junto ao relógio. |

O projeto foi testado no Windows 11 x64 com [Windows Terminal](https://github.com/microsoft/terminal/releases/latest) e [PowerShell 7](https://github.com/PowerShell/PowerShell/releases/latest). Mantenha os dois atualizados. O aplicativo usa a interface nativa em Rust e dispensa WebView2. Os arquivos são distribuídos sem assinatura digital e o Windows pode mostrar um aviso.

Para atualizar, use **Sair do Órbita** na bandeja antes de executar o novo instalador ou substituir o portátil. Para desinstalar, use **Configurações → Aplicativos → Aplicativos instalados** ou apague o executável portátil. O catálogo é preservado.

## Primeiro comando

1. Abra o catálogo pelo ícone da bandeja ou com **Ctrl + Alt + Shift + F10**.
2. Selecione **Novo comando** e informe o título `Versão do PowerShell` e o comando `$PSVersionTable.PSVersion`.
3. Clique em **Salvar** e depois em **▶ Executar**. A nova aba continua disponível para digitar outros comandos.
4. Reabra o Órbita e use **Ctrl + F** para pesquisar. A busca ignora acentos e maiúsculas. Os ícones de lápis e lixeira permitem editar e excluir.

Minimizar ou fechar recolhe a janela. Se o atalho estiver ocupado, clique no ícone da bandeja. Se o disparo falhar, reabra o catálogo para ler o aviso.

### Exemplos

| Título | Comando |
| --- | --- |
| Abrir pasta de projetos | `Set-Location "$HOME\Projetos"` |
| Status do repositório | `Set-Location 'C:\Projetos\app' && git status --short --branch` |
| Retomar sessão do Claude Code | `Set-Location 'C:\Projetos\app' && claude --resume revisao-local` |

Ajuste os caminhos e o nome da sessão. Cada comando depende das ferramentas que ele chama. O PowerShell carrega o perfil do usuário.

## Dados locais

O instalador e o portátil usam o mesmo catálogo por conta do Windows em `%LOCALAPPDATA%\Orbita\comandos.json`. A primeira execução em uma conta nova começa vazia. O aplicativo grava as alterações por substituição atômica e mantém uma instância por catálogo.

Os comandos ficam em texto legível e rodam com as permissões da sua conta. Evite incluir senhas ou chaves. Para migrar, encerre o Órbita, faça uma cópia do catálogo de destino e transfira o arquivo para a mesma pasta na nova conta.

## Arquitetura

| Caminho | Responsabilidade |
| --- | --- |
| `src/catalog.rs`, `src/storage.rs` | Validação, busca e persistência do catálogo |
| `src/terminal.rs` | Seleção da janela e envio do comando ao PowerShell 7 |
| `src/desktop/`, `src/ui/` | Bandeja, atalho global, janela e interface egui |
| `build.rs`, `installer/` | Ícones, metadados da versão e instalador NSIS |
| `tests/`, `scripts/` | Testes no Windows e empacotamento |

As decisões técnicas estão em [docs/adr](docs/adr). Os requisitos atuais estão em [openspec/specs](openspec/specs) e o histórico em [openspec/changes/archive](openspec/changes/archive).

## Compilar e verificar

Use Rust 1.95 ou posterior com o toolchain Windows MSVC, Windows SDK e PowerShell 7. Para validar as especificações, instale também o CLI do OpenSpec.

```powershell
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
cargo build --release --locked
openspec validate --all --strict
```

O binário fica em `target\release\orbita-terminal.exe`. Passe `--mostrar` para já abrir o catálogo. Use a variável `ORBITA_DATA_DIR` com uma pasta temporária para separar os testes do catálogo pessoal.

### Ensaios interativos

Use uma sessão Windows desbloqueada. O teste Rust abre duas abas em uma janela nomeada e isolada do Windows Terminal.

```powershell
cargo test --test terminal_real --locked -- --ignored --nocapture
```

O ensaio do botão **Executar** usa uma cópia ZIP oficial do Windows Terminal em [modo portátil](https://learn.microsoft.com/pt-br/windows/terminal/distributions#terminal-do-windows-portátil) com o arquivo `.portable` ao lado de `WindowsTerminal.exe`. Comece com essa cópia fechada e o atalho global livre. O script cria um catálogo temporário, verifica a bandeja e o atalho, aciona o botão e confirma duas sessões interativas distintas na mesma janela.

```powershell
cargo build --release --locked --features desktop-qa --target-dir target/desktop-qa
powershell.exe -NoProfile -File .\scripts\Testar-Desktop.ps1 -Aplicativo .\target\desktop-qa\release\orbita-terminal.exe -TerminalPortatil 'C:\caminho\terminal-portatil\wt.exe'
```

A opção `desktop-qa` habilita a escolha do terminal portátil para o ensaio. Distribua a compilação padrão.

## Contribuir e publicar

Abra um pull request para a `main`. O [CI](.github/workflows/ci.yml) executa o check `testes` no Windows a cada pull request e push na `main`. Ele verifica formatação, testes automáticos e Clippy.

Para empacotar localmente, instale o NSIS 3 e use `./scripts/Empacotar.ps1` no PowerShell 7. Se necessário, passe `-Makensis` com o caminho de `makensis.exe`. Os dois executáveis ficam em `dist/`. Em um perfil limpo, rode `./scripts/Testar-Instalador.ps1 -Versao 0.1.3` com a versão empacotada.

Para publicar uma nova versão, atualize `Cargo.toml`, `Cargo.lock` e as [notas](.github/release-notes.md). Depois de integrar e validar a versão na `main`, envie a tag correspondente.

```powershell
$versao = (cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json).packages[0].version
git tag "v$versao"
git push origin "v$versao"
```

O [workflow de release](.github/workflows/release.yml) verifica a versão, roda os testes, gera os dois formatos e testa instalação e desinstalação antes de publicar. A execução manual pelo GitHub Actions guarda os arquivos para ensaio sem criar uma release.
