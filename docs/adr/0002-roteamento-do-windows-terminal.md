# ADR 0002 · Roteamento do Windows Terminal

## Estado

Aceita em 8 de dezembro de 2026.

## Decisão

Em produção disparar `wt.exe -w last new-tab --reloadEnvironment` com argumentos separados. A janela elegível é escolhida pelo Windows Terminal no contexto do usuário e da elevação do Órbita. O Windows Terminal cria uma janela se nenhuma estiver disponível. O app solicita o despacho antes de qualquer mudança de foco ou recolhimento que faça parte da sua interface.

Descobrir um único caminho atual para `wt.exe` e um único caminho atual para `pwsh.exe` em cada disparo. Consultar locais usuais de instalação e o PATH persistente atualizado. Indisponibilidade de uma dependência é erro recuperável de execução e preserva o acesso ao catálogo.

Passar o corpo como `-EncodedCommand` em Base64 de UTF-16LE para que a sintaxe permaneça a cargo do PowerShell. Carregar o perfil normal do PowerShell, começar na pasta de perfil do usuário e solicitar ao Windows Terminal um ambiente novo, sem depender do ambiente herdado do processo residente. A variável sintética disponível apenas no processo que chamou `wt.exe` ficou ausente na aba no teste local de `--reloadEnvironment`. Usar `-NoExit` para manter o prompt quando o próprio comando permite. Usar o título do item como rótulo inicial com prefixo Órbita e tratar o ponto e vírgula no rótulo como separador visual `·`. Usar `--useApplicationTitle` para deixar a CLI atualizar esse rótulo. O título armazenado e o comando mantêm seu conteúdo.

Executar o despacho fora da thread gráfica. O resultado dessa operação indica apenas envio ou erro observável do despacho. A execução e a saída interativa pertencem à aba.

## Consequências

O limite de 8.000 unidades UTF-16 dá margem para a codificação ao transportar uma linha de comando no Windows. O despachante recebe um alvo configurável nos testes. O produto usa a política da janela mais recente. Os testes com alvo nomeado isolam as abas do usuário. O fluxo de produção é verificado em um Windows de teste com o Terminal fechado e depois aberto. [Windows Terminal](https://learn.microsoft.com/pt-br/windows/terminal/command-line-arguments) · [PowerShell](https://learn.microsoft.com/pt-br/powershell/module/microsoft.powershell.core/about/about_pwsh)
