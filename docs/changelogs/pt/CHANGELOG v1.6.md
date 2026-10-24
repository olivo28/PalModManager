# Registro de Alterações (Changelog)

Todas as alterações notáveis deste projeto serão documentadas neste arquivo.

## [1.6.2] - 2026-08-25

### Added
- **Fallback Universal de Imagens via DNS-over-HTTPS (DoH)**: Proxy DoH integrado (`DNS do Sistema → Cloudflare 1.1.1.1 → Google 8.8.8.8`) em todas as telas para contornar bloqueios de operadoras nos servidores de imagens do Nexus (`staticdelivery.nexusmods.com`), com cache local WebP no disco.
- **Aba de Configurações de Rede e Fontes**: Aba dedicada com seleção de DNS (Automático, Sistema, Cloudflare, Google), inspeção e limpeza de cache com 1 clique e links verificados para os repositórios oficiais de UE4SS e PalSchema.
- **Filtro de Instalação e Ordenação na Biblioteca**: Filtros por status de instalação (Todos, Instalados, Não Instalados, Atualizações Disponíveis) e ordenação flexível (Nome A-Z, Instalados Primeiro, etc.) nas bibliotecas Local e Workshop.
- **Descompressão Nativa de 7-Zip e Múltiplos Codecs**: Inclusão de `sevenz-rust` e codecs estendidos (LZMA, LZMA2, Bzip2, Zstd) para extrair arquivos `.7z` e `.zip` diretamente sem depender de ferramentas externas como `tar.exe`.
- **Identidade Visual Oficial do PalSchema**: Ícone oficial `{ p }` fornecido por Okaetsu.

### Fixed
- **Links Externos nas Configurações**: Botões "Ver Código-Fonte ↗" direcionados corretamente para o navegador padrão do sistema.
- **Tecla Escape no Visualizador de Imagens**: Tecla `Escape` fecha instantaneamente a visualização em tela cheia e o modal de detalhes.
- **Renovação de Sessão Nexus OAuth**: Resolução de erros 401/402 por inatividade com renovação automática de tokens e fallback anônimo para consultas públicas.
- **Ciclo de Piscamento de Imagens**: Correção de loops de recarga causados por ícones ausentes em versões portáteis.
- **Prioridade de Detecção do PalSchema**: Melhoria na identificação de mods de dados do PalSchema.

---

## [1.6.1] - 2026-08-25

### Added
- **Gerenciamento de Armazenamento e Cache**: Inspetor de espaço em disco nas Configurações com limpeza de downloads temporários e biblioteca de mods com 1 clique.
- **Selo de Instalado nos Detalhes**: Exibição do selo ativo `Instalado (vX.Y.Z)` ao inspecionar mods já presentes no gerenciador.
- **Localização Completa de Armazenamento**: Tradução de todos os novos controles nos 6 idiomas.

### Changed
- **Downloads Diretos via CDN HTTP**: Suporte a links diretos HTTP/HTTPS ao lado do protocolo `nxm://`.
- **Liberação de Arquivos após Download**: Fechamento imediato de identificadores de arquivos para evitar bloqueios do sistema operacional.
- **Largura Otimizada do Modal de Atualização**: Espaço ampliado para exibição confortável de notas e comparador de configurações.

### Fixed
- **Travamento na Análise do Instalador**: Correção de erro `ReferenceError` durante a comparação de versões.
- **Encerramento por Instância Duplicada**: Resolução de falso positivo no detector de instância única.
- **Deformação de Imagem no Instalador**: Preservação de proporções no cartão de visualização.

---

## [1.6.0] - 2026-08-24

### Added
- **Aba Descobrir com Nexus Mods**: Navegador de mods integrado com busca em tempo real, filtros avançados, ordenação e instalação em 1 clique.
- **Modal Completo de Detalhes**: Visualização enriquecida com formatação BBCode para HTML, lista categorizada de arquivos, selos de antivírus e histórico de versões.
- **Autenticação Nexus Mods OAuth 2.0 (SSO)**: Login com 1 clique, armazenamento criptografado e estatísticas de perfil.
- **Ações Sociais e Detecção de Autoria**: Endossar, seguir e interagir com posts diretamente no app com identificação de autor (`👑 Autor`).
- **Manipulador de Protocolo NXM (`nxm://`)**: Downloads diretos com bandeja de fila em tempo real e instalação automática.
- **Mesclagem Inteligente de Arquivos Lua (`.lua`)**: Preservação automática de teclas e opções personalizadas durante atualizações de mods.
- **Tradução Global**: Cobertura completa em todos os 6 idiomas suportados.

### Changed
- **Navegação por Componentes**: Botões para abrir diretamente pastas específicas de cada mod.
- **Higienização de Pastas Extraídas**: Prevenção de achatamento de pastas com o mesmo nome do mod.

### Fixed
- **Preservação de Subpastas de Ordem no PalSchema**: Manutenção de prefixos numéricos sem pastas redundantes.
- **Caminhos Duplicados no UE4SS**: Correção de aninhamento indevido de diretórios.
- **Ocultação de Credenciais no Banco de Dados**: Máscara para tokens sensíveis no inspetor.

---

### 💬 Comunidade e Suporte
Participe da nossa comunidade oficial no Discord:
* **Discord:** [Servidor Oficial do Discord (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)
* **Apoie:** [Pague um café no Ko-fi](https://ko-fi.com/olivo28)

---

### 📦 Instruções de Instalação
*   **Versão Portátil:** Baixe `palmodmanager.exe` e execute diretamente.
*   **Instalador Completo:** Baixe `PalModManager_1.6.2_x64-setup.exe` e siga o assistente.
