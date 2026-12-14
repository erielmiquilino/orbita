## Why

A execução recorrente de comandos depende de recuperar e colar texto em um terminal. Um catálogo pesquisável na bandeja reduz esse fluxo a encontrar um título e clicar em Executar.

## What Changes

- Criar o Órbita, aplicativo desktop local para Windows com início recolhido na bandeja e atalho global.
- Armazenar localmente pares de título e comando, com criação, edição, exclusão confirmada e busca incremental.
- Abrir cada execução em uma nova aba da janela mais recente do Windows Terminal, ou criar uma janela quando necessário.
- Validar os fluxos com testes de domínio, persistência, interface e execução real no Windows.

## Capabilities

### New Capabilities

- `catalogo-de-comandos`: cadastro local, busca e manutenção.
- `execucao-no-terminal`: envio de PowerShell interativo à janela correta.
- `aplicativo-na-bandeja`: ciclo de vida do aplicativo no Windows.

### Modified Capabilities

Nenhuma. Esta mudança cria o aplicativo.

## Impact

Requer Windows Terminal e PowerShell 7 para executar comandos. A entrega inclui um executável Windows e o código-fonte local.
