# execucao-no-terminal Specification

## Purpose
Executar um comando salvo em uma aba interativa do PowerShell no Windows Terminal.
## Requirements
### Requirement: Disparar comandos em novas abas
O Órbita SHALL usar a janela elegível mais recente do Windows Terminal e criar uma janela quando nenhuma estiver aberta. O comando SHALL executar em uma aba nova e interativa do PowerShell 7.

#### Scenario: Recolher ao executar
- **WHEN** a pessoa aciona Executar pelo ícone ou pelo teclado
- **THEN** o aplicativo processa a solicitação de execução em segundo plano e recolhe a janela para a bandeja ao fim da tentativa de despacho
- **AND** se o despacho falhar, o aviso estará disponível na próxima abertura do catálogo

#### Scenario: O Windows Terminal está aberto
- **WHEN** a pessoa aciona Executar com uma janela elegível do Windows Terminal aberta
- **THEN** a janela usada mais recentemente ganha uma aba selecionada e utilizável, com uma nova sessão PowerShell, e preserva as sessões das abas anteriores

#### Scenario: O Windows Terminal está fechado
- **WHEN** a pessoa executa um comando em uma sessão Windows sem janelas do Windows Terminal
- **THEN** uma janela do Windows Terminal aparece com a aba aberta e executa o comando uma vez

#### Scenario: Executar conteúdo PowerShell
- **WHEN** o comando tem espaços, aspas, ponto e vírgula, acentos ou quebras de linha
- **THEN** o PowerShell interpreta o texto completo na nova aba, com entrada e saída conectadas ao terminal
- **AND** a aba oferece um prompt ao final quando o próprio comando mantém o shell aberto

#### Scenario: Ambiente e identidade da aba
- **WHEN** a pessoa executa um comando após editar as variáveis persistentes do usuário no Windows
- **THEN** a nova aba usa o ambiente atualizado, recebe um rótulo inicial associado ao item e permite que a CLI atualize o título

### Requirement: Informar falhas de despacho recuperáveis
O catálogo SHALL permanecer utilizável mesmo quando uma dependência de execução estiver indisponível. Cada acionamento SHALL conferir a instalação atualmente disponível do Windows Terminal e do PowerShell 7 antes de enviar o comando.

#### Scenario: Dependência ausente
- **WHEN** Executar é acionado e falta o Windows Terminal ou o PowerShell 7
- **THEN** ao reabrir, a janela informa qual dependência falta e permite nova tentativa depois que ela estiver disponível, sem reiniciar o Órbita

#### Scenario: Falha de inicialização
- **WHEN** há erro ao iniciar o cliente Windows Terminal ou o cliente retorna uma falha observável de despacho
- **THEN** ao reabrir, a interface mostra a falha e libera o comando para nova tentativa

#### Scenario: Despacho aceito
- **WHEN** o aplicativo envia a solicitação ao Windows Terminal
- **THEN** o retorno ao usuário descreve o envio, enquanto a saída e o resultado do comando aparecem na aba
