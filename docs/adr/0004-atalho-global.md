# ADR 0004 · Atalho global do Órbita

## Estado

Aceita para revisão em 8 de dezembro de 2026.

## Decisão

Usar **Ctrl+Alt+Shift+F10**. Registrar a combinação global no Windows enquanto o Órbita estiver aberto, sem repetição ao segurar a tecla. O atalho mostra e foca o catálogo quando ele está recolhido, minimizado ou atrás de outra janela. Quando o Órbita está em foco, o atalho recolhe a janela e mantém o processo na bandeja.

Se o Windows rejeitar o registro, mostrar que o atalho está indisponível na interface e manter a bandeja como ponto de acesso. O programa deixa o atalho livre ao sair. A primeira versão usa uma combinação fixa.

## Validação da escolha

- Os atalhos padrão consultados de Windows 11, Windows Terminal, VS Code, Visual Studio, Rider/IntelliJ, Chrome, Edge, Word, Excel e Teams não documentam a combinação escolhida. O Windows aceitou registrá-la e liberá-la na máquina de referência. O arquivo local de atalhos encontrado para as ferramentas verificadas não tinha essa combinação. [Windows](https://support.microsoft.com/en-us/accessibility/windows/keyboard-shortcuts-in-windows) · [Windows Terminal](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/actions) · [VS Code](https://github.com/microsoft/vscode-docs/blob/main/build/keybindings/doc.keybindings.win.json) · [Visual Studio](https://learn.microsoft.com/en-us/visualstudio/ide/default-keyboard-shortcuts-in-visual-studio?view=visualstudio) · [Rider](https://www.jetbrains.com/help/rider/Keymaps_Comparison_Windows.html) · [Chrome](https://support.google.com/chrome/answer/157179?hl=en) · [Edge](https://support.microsoft.com/en-us/edge/keyboard-shortcuts-in-microsoft-edge) · [Word](https://support.microsoft.com/en-us/accessibility/word/keyboard-shortcuts-in-word) · [Excel](https://support.microsoft.com/en-us/accessibility/excel/keyboard-shortcuts-in-excel) · [Teams](https://support.microsoft.com/en-us/accessibility/teams/keyboard-shortcuts-for-microsoft-teams)
- F11 com os mesmos modificadores conflita com **Step out current process** no Visual Studio. Espaço com os mesmos modificadores conflita com **Add tab to selection** no Visual Studio. F9 com esses modificadores é usado pelo Excel para recalcular fórmulas e dependências. [Visual Studio](https://learn.microsoft.com/en-us/visualstudio/ide/default-keyboard-shortcuts-in-visual-studio?view=visualstudio) · [Excel](https://support.microsoft.com/en-us/accessibility/excel/keyboard-shortcuts-in-excel)
- O registro do Windows detecta disputas com outros atalhos globais ativos. Extensões, remapeadores e atalhos locais personalizados podem introduzir colisões particulares. [RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey)
