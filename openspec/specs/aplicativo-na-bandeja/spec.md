# aplicativo-na-bandeja Specification

## Purpose
Manter o Órbita disponível na bandeja do Windows com acesso rápido à janela do catálogo.
## Requirements
### Requirement: Ficar disponível na bandeja do Windows
O aplicativo SHALL fazer a primeira inicialização bem-sucedida recolhido, sem exibir a janela do catálogo antes de um pedido de abertura, e oferecer ações Abrir e Sair na bandeja.

#### Scenario: Reabrir com busca pronta
- **WHEN** a pessoa abre o aplicativo pela bandeja
- **THEN** o catálogo aparece com a busca pronta para receber texto, ou com o diálogo que estava aberto

#### Scenario: Fechar a interface
- **WHEN** a pessoa fecha a janela do catálogo
- **THEN** a janela é recolhida e o aplicativo permanece disponível na bandeja

#### Scenario: Minimizar a janela
- **WHEN** a pessoa minimiza a janela com o botão do Windows ou o sistema solicita a minimização
- **THEN** a janela é recolhida da barra de tarefas e o Órbita permanece disponível na bandeja

#### Scenario: Encerrar explicitamente
- **WHEN** a pessoa seleciona Sair
- **THEN** o aplicativo aguarda a gravação pendente e encerra em caso de sucesso ou apresenta o erro de gravação com possibilidade de nova tentativa

#### Scenario: Abrir o executável uma segunda vez
- **WHEN** a pessoa inicia o executável e já existe uma instância para o mesmo catálogo no desktop atual
- **THEN** a instância ativa mostra o catálogo e o novo processo encerra sem iniciar outro gravador
- **AND** se a ativação não for possível, a nova instância exibe uma mensagem com a forma de abrir o Órbita pela bandeja

#### Scenario: Falha ao iniciar
- **WHEN** o catálogo está inválido ou inacessível, ou o aplicativo não consegue disponibilizar o ícone na bandeja
- **THEN** é mostrado um erro visível antes de encerrar, com o caminho do catálogo quando a falha se refere a ele
- **AND** o arquivo existente permanece preservado

### Requirement: Alternar a janela com atalho global
O aplicativo SHALL tentar registrar Ctrl+Alt+Shift+F10 no Windows. O registro SHALL evitar repetição durante a mesma pressão de tecla e SHALL ser liberado ao encerrar o processo.

#### Scenario: Mostrar a janela por teclado
- **WHEN** o atalho é acionado com a janela recolhida, minimizada ou fora de foco
- **THEN** o catálogo aparece, recebe foco e oferece a busca ou o diálogo em andamento

#### Scenario: Recolher a janela por teclado
- **WHEN** o atalho é acionado com o Órbita em foco
- **THEN** a janela é recolhida e o processo permanece na bandeja

#### Scenario: Combinação já registrada
- **WHEN** o Windows rejeita o registro do atalho
- **THEN** a interface indica a indisponibilidade e a abertura pela bandeja permanece disponível

### Requirement: Acessar comandos com teclado
A janela SHALL expor rótulos para pesquisa, cadastro e ações de cada comando, com foco visível e navegação por teclado. Editar, Excluir e Executar SHALL ser apresentados como ícones alinhados na linha do comando, com rótulos acessíveis e dicas de uso.

#### Scenario: Abrir e executar sem mouse
- **WHEN** a pessoa busca um comando com o teclado e foca o botão Executar desse resultado
- **THEN** pressionar Enter aciona o mesmo fluxo que clicar no botão
