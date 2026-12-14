# ADR 0003 · Catálogo local com gravação atômica

## Estado

Aceita em 8 de dezembro de 2026.

## Decisão

Armazenar registros com IDs estáveis em JSON versionado em `%LOCALAPPDATA%\Orbita\comandos.json`. Serializar a alteração em arquivo temporário no mesmo diretório, sincronizar e substituir o anterior. Manter uma trava de arquivo por catálogo enquanto o Órbita rodar.

Uma única rotina de gravação em segundo plano admite no máximo uma alteração pendente. Cada operação parte do catálogo confirmado. Busca e execução continuam sobre essa versão. A interface aplica a versão candidata somente na confirmação de sucesso em disco. Em caso de falha, mantém o catálogo anterior e preserva o conteúdo que estava em edição para repetir a gravação. Ao pedir Sair, aguarda a gravação pendente ou mostra o erro.

## Consequências

O catálogo pode ser copiado como um arquivo. Arquivo inválido ou inacessível gera erro de inicialização visível, com o caminho e preservação do conteúdo. A troca de arquivo protege contra gravações parciais durante uso normal e a durabilidade após falha física depende do sistema de arquivos. Comandos são texto legível no perfil local. [tempfile](https://docs.rs/tempfile/latest/tempfile/struct.NamedTempFile.html#method.persist)
