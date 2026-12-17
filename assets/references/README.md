# Referências visuais WinMcDock

Wireframes estáticos de baixa fidelidade reconstruídos a partir das telas discutidas no chat. Não são screenshots de software funcional. Valores, cores e dimensões ilustrativos.

- `control-center/`: onze telas, mesma estrutura de navegação.
- `system-tray/`: menu rápido.
- `popovers/`: interfaces auxiliares, incluindo funções futuras.
- `dock/`: conceitos visuais anteriores convertidos para WebP.

A Dock é sempre um único container horizontal que inclui aplicativos e controles do sistema. Não renderizar ícones de letras ou placeholders na aplicação final: extrair ícones reais. Os controles dependentes de plataforma devem respeitar Capabilities e fallbacks. Não tratar métricas ou recursos futuros como implementados.
