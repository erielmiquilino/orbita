## Context

O Órbita é um aplicativo desktop local para Windows 11 x64. O protótipo executou `claude --version` em uma aba nova na janela original do Windows Terminal. Os comandos de sessão são um exemplo do uso recorrente de PowerShell com troca de diretório e argumentos.

## Goals

- Iniciar manualmente e recolhido na bandeja, e alternar com um atalho global.
- Encontrar, cadastrar, editar, excluir e executar comandos em uma interface contemporânea.
- Preservar o texto PowerShell e entregar saída e entrada interativas no Windows Terminal.
- Manter persistência e despacho fora da thread gráfica e aguardar eventos em repouso.
- Entregar código e executável Windows reproduzível em um repositório Git local.

## Decisions

- A interface usa Rust, egui/eframe com Glow e AccessKit. Um cabeçalho traz a ação de cadastro, seguida por busca e lista. Um diálogo edita título e comando; a exclusão pede confirmação. A interface tem foco visível e rótulos para navegação por teclado.
- O host Windows coordena tray-icon, global-hotkey, janela nativa e callbacks. Recebe ações Mostrar, Alternar e Sair pela mesma fila de eventos. A janela começa oculta com a técnica da ADR 0001. O atalho Ctrl+Alt+Shift+F10 mostra e foca quando a janela está oculta ou desfocada e recolhe quando está ativa. Uma segunda abertura do executável tenta sinalizar Mostrar à instância existente. Falhas de inicialização usam aviso visível.
- O catálogo usa JSON local versionado, trava exclusiva e gravação em arquivo temporário com troca atômica. A pesquisa usa todos os termos, sem distinguir caixa ou acento, em título e comando. O catálogo permite títulos iguais e identifica ações pelo ID.
- Há somente uma gravação pendente. O host aplica a alteração ao último catálogo confirmado e entrega a versão candidata à rotina de disco. A visualização troca de versão após sucesso. Um erro mantém o estado anterior, o texto digitado e a opção de repetir. O host aguarda o resultado se a pessoa pedir Sair nesse intervalo.
- O despachante recebe título e corpo como dados. Em produção, resolve as dependências a cada pedido e usa `wt.exe -w last new-tab --reloadEnvironment`. Abre PowerShell 7 com perfil normal, diretório inicial do usuário, comando codificado e prompt após a execução. A ADR 0002 define ambiente, títulos e estado de retorno. Dependência ausente preserva o catálogo e permite nova tentativa.
- Um disparo pendente impede duplicação acidental do mesmo comando. O despacho ocorre antes de uma alteração de foco pelo Órbita. A interface comunica falhas observáveis e separa envio de execução. Sincronização, descoberta de sessões e execução agendada ficam fora do escopo inicial.

## Verification

- Rodar formatação, Clippy e os testes de domínio, persistência e interface. Usar um despachante falso na interface para provar que o clique e o Enter enviam exatamente o título e o texto do item selecionado uma vez. Simular gravação atrasada, erro de gravação e indisponibilidade de dependência.
- Usar um alvo nomeado em um teste Windows Terminal isolado. Confirmar dois PIDs de PowerShell e dois WT_SESSION distintos associados ao mesmo HWND raiz do Windows Terminal. Manter a primeira aba aberta até confirmar a segunda, verificar que a segunda foi selecionada e exigir stdin e stdout conectados ao terminal. Validar o texto executado, incluindo Unicode, aspas, ponto e vírgula, múltiplas linhas e `&&`. Usar scripts de diagnóstico que encerram somente suas próprias abas.
- Rodar o fluxo real do botão Executar em sessão Windows de teste separada, com o alvo de produção. Começar com zero janelas do Windows Terminal, provar a criação da primeira e, com o Terminal aberto, provar a segunda aba na janela mais recente. Registrar janelas, sessões e marcador do comando. Usar comandos benignos e dados de teste. A confirmação com alvo nomeado e a verificação do caminho de produção atendem propósitos diferentes.
- Conferir a dependência ausente e recuperada, o ambiente recarregado, o erro de inicialização visível, a segunda abertura, a reabertura por bandeja e atalho, o estado vazio e sem resultados, e a interface a 125% de escala. No início oculto, medir `IsWindowVisible` e `DWMWA_CLOAKED` até o pedido de abertura.
- Medir tamanho do executável, memória privada, atividade de CPU em repouso e tempo de reabertura numa máquina Windows de referência. Registrar configuração e versão. As metas de referência são ausência de atividade periódica própria enquanto oculto, até 100 MiB de memória privada em repouso e reabertura abaixo de 500 ms na maior parte das tentativas.

## Risks / Trade-offs

- Windows Terminal e PowerShell 7 são exigidos na execução, e o usuário pode corrigir a instalação com o catálogo aberto.
- O JSON contém texto legível. Comandos que precisam de segredos podem consultá-los pelo ambiente ou pelo mecanismo que já usam.
- Restrições de foco do Windows e atalhos personalizados precisam de verificação no desktop real.

## Revisão de prontidão

Em 8 de dezembro de 2026, Codex e Claude Opus 5.5 com esforço `xhigh` revisaram a mudança. A primeira rodada apontou lacunas no aceite do roteamento e da interatividade, início oculto, recuperação de dependências, avisos de inicialização, ordem da gravação, ambiente da aba e título dinâmico. A segunda rodada aprovou os contratos revisados para desenvolvimento, sem achados materiais abertos.

A base preliminar passou em 13 testes de Rust, incluindo PowerShell real. As reproduções isoladas confirmaram duas sessões interativas na mesma janela, despacho do comando no limite de 8.000 unidades UTF-16 e zero amostras visíveis antes de mostrar a janela com o cloak DWM. O teste local de `--reloadEnvironment` confirmou que uma variável exclusiva do lançador ficou fora da nova aba. O Windows aceitou registrar e liberar Ctrl+Alt+Shift+F10 e recusou uma segunda reserva simultânea. O teste completo com a aplicação integrada e a política de produção permanece na tarefa 3.2.

## Aceite da implementação

A validação de 8 de dezembro de 2026 passou em Windows 11, build 26100, a 125% de escala. Foram executados 24 testes automatizados e o ensaio Rust interativo na instalação local do Windows Terminal. O teste desktop clicou no botão Executar no app compilado em release com a feature de QA. A primeira execução criou a janela da distribuição portátil oficial 1.25.3131.0. A segunda manteve o mesmo HWND, abriu uma nova aba selecionada e preservou a primeira. As duas sessões chegaram ao prompt com PowerShell 7.6.10 e entrada e saída conectadas ao Terminal.

| Verificação no desktop | Resultado |
| --- | --- |
| Início recolhido, atalho, segunda abertura e botão X | Nenhuma amostra de janela visível no início. Atalho, abertura da instância existente e recolhimento confirmados. |
| Atalho ocupado e catálogo inválido | A janela permaneceu acessível com a bandeja disponível. O erro do catálogo incluiu o caminho e preservou o arquivo. |
| Recursos em repouso | 57 a 58 MiB de memória privada. De 0 a 15,6 ms de CPU em amostras de 1,25 s. |
| Latência de reabertura | 114 ms nas duas provas por clique em release. |
| Isolamento | Distribuição oficial do Windows Terminal em modo portátil, com o mesmo roteamento da última janela usado no produto. A instalação normal e o catálogo do usuário ficaram fora da prova. |
