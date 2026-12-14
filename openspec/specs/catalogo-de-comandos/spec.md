# catalogo-de-comandos Specification

## Purpose
Manter e pesquisar a coleção local de comandos PowerShell que a pessoa deseja reutilizar no Órbita.
## Requirements
### Requirement: Gerenciar comandos salvos
O aplicativo SHALL cadastrar, editar e excluir comandos com título e corpo PowerShell. O corpo SHALL preservar o texto digitado e a exclusão SHALL exigir confirmação. As operações SHALL identificar cada item pelo próprio ID, inclusive quando títulos coincidem.

#### Scenario: Salvar e reiniciar
- **WHEN** a pessoa salva um título e um comando válidos
- **THEN** o item aparece no catálogo após a confirmação em disco e continua disponível no próximo uso

#### Scenario: Corrigir dados inválidos
- **WHEN** o título ou o corpo são inválidos
- **THEN** o editor informa o problema e preserva o que foi digitado

#### Scenario: Excluir um item específico
- **WHEN** a pessoa confirma a exclusão de um comando
- **THEN** somente aquele item é removido do catálogo persistente

#### Scenario: Gravação em andamento
- **WHEN** uma alteração aguarda a confirmação do disco
- **THEN** o aplicativo impede novas alterações até concluir a atual, continua responsivo e mantém o último estado confirmado

#### Scenario: Falha ao salvar
- **WHEN** o armazenamento falha ao gravar uma criação ou edição
- **THEN** o aplicativo mantém o catálogo confirmado e o editor aberto com título e comando digitados, informa a falha e permite tentar novamente

#### Scenario: Falha ao excluir
- **WHEN** o armazenamento falha ao gravar uma exclusão
- **THEN** o item permanece disponível, a interface informa a falha e a exclusão pode ser solicitada novamente

### Requirement: Buscar no catálogo
A busca SHALL filtrar imediatamente por termos em títulos e comandos, ignorando caixa e acentos.

#### Scenario: Termos em campos diferentes
- **WHEN** a busca tem um termo no título e outro no comando da mesma entrada
- **THEN** a entrada aparece mesmo que caixa ou acentos sejam diferentes
