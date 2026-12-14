Guarde comandos PowerShell por título e abra cada um em uma nova aba do Windows Terminal. Use **Ctrl + Alt + Shift + F10** para mostrar ou recolher o catálogo.

## Qual arquivo baixar

Na seção **Assets**, escolha um dos dois executáveis para Windows x64.

| Arquivo | Quando usar |
| --- | --- |
| **`*-setup.exe`** | **Recomendado.** Instala na sua conta, cria o atalho Órbita no menu Iniciar e permite desinstalar pelas Configurações do Windows. |
| **`*-portable.exe`** | Salve em uma pasta e abra diretamente. O Órbita começa recolhido na bandeja. |

Os arquivos **Source code** são para desenvolvimento. Para atualizar, selecione **Sair do Órbita** na bandeja antes de instalar ou trocar o executável.

## Antes de abrir

Use [Windows Terminal](https://github.com/microsoft/terminal/releases/latest) e [PowerShell 7](https://github.com/PowerShell/PowerShell/releases/latest) atualizados. Os executáveis do Órbita não têm assinatura digital e o Windows pode exibir um aviso.

## Primeiro comando

1. Clique no ícone da bandeja ou use **Ctrl + Alt + Shift + F10**.
2. Em **Novo comando**, digite `Versão do PowerShell` no título e `$PSVersionTable.PSVersion` no comando.
3. Salve e clique em **▶ Executar**. O Órbita volta para a bandeja e o resultado aparece no terminal.

## Dados locais

Cada usuário começa com seu próprio catálogo. As duas versões usam `%LOCALAPPDATA%\Orbita\comandos.json` e a desinstalação preserva esse arquivo. Os comandos são armazenados em texto legível e executados com as permissões do usuário. Evite guardar senhas ou chaves nos comandos.

Veja os [atalhos, exemplos e instruções de uso](https://github.com/erielmiquilino/orbita#readme).
