## 1. Fundação

- [x] 1.1 Inicializar Git, Cargo e OpenSpec e documentar as ADRs.
- [x] 1.2 Completar domínio do catálogo, armazenamento versionado e confirmação serial de gravação.

## 2. Aplicativo Windows

- [x] 2.1 Implementar a visualização, pesquisa, editor, exclusão confirmada e acionamento de Executar.
- [x] 2.2 Implementar bandeja, atalho, início oculto, foco, segunda abertura e falhas visíveis de inicialização.
- [x] 2.3 Implementar redescoberta de dependências e despacho PowerShell com ambiente atualizado e alvo injetável.
- [x] 2.4 Integrar ações da visualização, resultados das tarefas e eventos do host no ciclo de vida da aplicação.

## 3. Validação

- [x] 3.1 Executar testes de domínio, persistência, interface e PowerShell e verificar alterações concorrentes, falhas e acionamentos duplicados.
- [x] 3.2 Em janela nomeada de teste, provar mesma janela, duas sessões distintas e interatividade. Em sessão Windows de teste sem Terminal aberto, disparar pelo botão com a política de produção e repetir depois com o Terminal aberto.
- [x] 3.3 Verificar início sem janela visível, segunda abertura, atalho, conflitos, bandeja, escala e recursos em repouso.
- [x] 3.4 Validar a especificação, gerar o executável de release e documentar o uso.

## Plano de execução

### Preparação sequencial

A coordenação registra a base local e fixa os contratos compartilhados antes de distribuir os arquivos.

- **Despachante** recebe ID, título e corpo. Usa a última janela elegível no produto ou uma janela nomeada no teste. Devolve confirmação de envio, dependência ausente com identificação do executável ou falha observável de despacho. A interface pode usar um despachante falso para testar o fluxo com clique e teclado.
- **Gravador** recebe uma alteração sobre o catálogo confirmado e devolve a versão persistida ou a falha. Há uma única alteração em andamento. A interface decide como preservar o diálogo e o rascunho quando recebe erro.
- **Host do Windows** entrega Mostrar, Alternar e Sair, disponibilidade do atalho e falha de inicialização ao controlador da aplicação. O encaminhamento da segunda instância aceita somente Mostrar.

### Desenvolvimento em até três frentes simultâneas

| Frente | Responsabilidade | Arquivos sob responsabilidade | Evidência esperada |
| --- | --- | --- | --- |
| 1. Catálogo e persistência | Concluir a tarefa 1.2 e a cobertura de persistência da 3.1. Reaproveitar as validações, a busca, os IDs e a troca atômica já preparados. | `src/catalog.rs`, `src/storage.rs` e testes de catálogo e armazenamento | Busca por acentos e termos, reinício, bloqueio de escrita simultânea, erro de disco, arquivo inválido preservado e reabertura depois da falha. |
| 2. Despacho no Windows Terminal | Concluir a 2.3, os testes PowerShell da 3.1 e o cenário isolado da 3.2. | `src/terminal.rs` e testes de despacho | Descoberta e recuperação de dependências, codificação literal, ambiente atual e duas sessões interativas distintas em uma única janela nomeada de teste. |
| 3. Interface e host Windows | Concluir 2.1 e 2.2 sobre os contratos compartilhados. Usar dependências falsas para a cobertura de interface da 3.1. | `src/main.rs`, módulos de interface e de host e seus testes | Cadastro, busca, edição, exclusão, execução via clique e Enter, visual atual em 125%, primeira abertura sem flash, atalho, segunda abertura e recuperação pela bandeja. |

A coordenação mantém o manifesto, o lockfile, os contratos compartilhados e o checklist da OpenSpec. Ela valida a fronteira entre as frentes antes de integrar. Mudanças de dependência e de contrato são coordenadas em um único ponto.

### Integração e aceite sequenciais

1. Integrar a interface aos módulos reais na tarefa 2.4. Verificar resultado de gravação, clique repetido durante despacho e Sair com gravação pendente. Repassar as falhas ao responsável pela frente correspondente.
2. Executar `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` e `cargo test --all-targets --locked`. Rodar separadamente os testes interativos em janelas nomeadas para preservar as sessões em uso.
3. Em sessão Windows de teste, rodar o fluxo de produção do botão Executar com zero janelas do Terminal e depois com uma janela aberta. Registrar HWND, sessões, seleção da aba e marcador de execução. Em uma execução que mantém o prompt aberto, conferir que é possível digitar um novo comando e ler a saída. Registrar as versões de Windows Terminal, PowerShell e Windows. Usar dados sintéticos e fechar apenas as janelas criadas pelo teste.
4. Executar 3.3 e 3.4. Conferir bandeja e atalho reais, a experiência a 125%, a CPU e memória em repouso e a latência de reabertura. Validar a OpenSpec, compilar o executável de release e registrar como executar e testar localmente.
