# ADR 0001 · Rust e interface nativa

## Estado

Aceita em 8 de dezembro de 2026.

## Contexto

O processo passa a maior parte do tempo recolhido na bandeja e deve responder rapidamente ao abrir o catálogo. A interface precisa ser personalizável e operar com mouse e teclado.

## Decisão

Usar Rust e eframe/egui com o renderizador Glow, por meio da janela nativa do Windows. Usar tray-icon e global-hotkey na mesma thread e acordar o loop gráfico somente em resposta a eventos após a inicialização. Usar AccessKit para expor nomes e ações dos controles. Compilar release otimizada para tamanho sem habilitar wgpu. O projeto usa Rust 1.95 ou posterior.

O eframe 0.38 torna a janela visível após o primeiro quadro, mesmo com `with_visible(false)`. Aplicar `DWMWA_CLOAK` no HWND durante a criação, antes desse quadro. Aplicar a ocultação real e confirmar que a janela ficou oculta antes de retirar o cloak. Se a primeira solicitação de abertura chegar durante essa transição, mostrá-la ao concluir a inicialização. Depois disso, callbacks de bandeja e atalho sinalizam o loop com `request_repaint` e o estado de visibilidade é tratado em `App::logic`. [eframe](https://docs.rs/eframe/latest/eframe/trait.App.html) · [DWM](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute)

## Consequências

No teste de início silencioso, a combinação de `IsWindowVisible` e `DWMWA_CLOAKED` deve indicar zero quadros visíveis antes de Abrir. O fechamento da janela recolhe o app. A bandeja indisponível na inicialização produz aviso nativo visível.

O armazenamento continua protegido por trava exclusiva. Se o executável for chamado de novo, ele sinaliza Mostrar para a instância dona do catálogo no desktop atual por um canal Windows local que aceita apenas essa ação. Quando possível, a segunda instância repassa o direito de ativar a janela. Caso indisponível, exibe instruções de acesso pela bandeja. [Ativação de janelas](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow)
