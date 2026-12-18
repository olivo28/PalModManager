# Registro de Alterações (Changelog)

Todas as alterações notáveis deste projeto serão documentadas neste arquivo.

## [1.7.4] - 2026-12-17

### Added
- **Auto-Atualizador Nativo**: Atualizações multiplataforma via GitHub Releases com progresso em tempo real e indicador na barra lateral.
- **Visualizador Integrado de Notas**: Histórico de versões pesquisável e filtrável em 6 idiomas na barra lateral e modal Sobre.
- **Instalador Inteligente de Mundos (`SaveGame`)**: Detecta arquivos `Level.sav`, cria slots isolados de 32 hex e faz backup automático antes de sobrescrever.
- **Visualizador `.docx`, Busca Fixa e Painéis Redimensionáveis**: Prévia Markdown segura de `.docx`, abertura externa, filtro fixo e divisores arrastáveis no Editor.
- **Novo Portal Web e GitHub Pages**: Portal SPA de alto contraste com URLs limpas, Theme Studio, especificações técnicas, página legal e 6 idiomas.

### Changed
- **Troca Diferencial de Perfis (Zero-IO)**: Mantém mods compartilhados intactos no disco ao trocar de perfil para transições instantâneas.
- **Inicialização Xbox Game Pass e Multi-Unidade**: Cascata de lançamento WinGDK em 5 níveis e detecção ampliada de `.GamingRoot` / `ModifiableWindowsApps`.
- **Polimento do Editor e Dumps UE4SS**: Ícones de pasta em mods, ícones de documento para `.txt`/`.docx` e detecção automática de bibliotecas Steam.
- **Blindagem Linux Wayland, Mesa EGL e DMA-BUF**: Exclui bibliotecas conflitantes no AppImage e define `WEBKIT_DISABLE_DMABUF_RENDERER=1` em Nvidia/Wayland.
- **Proteção de Segurança**: Bloqueia path traversal (`..`), mascara tokens OAuth nos logs e sanitiza prévias HTML.

### Fixed
- **Perda de Mods na Troca de Perfil (`switch_profile`)**: Impede a remoção de mods ativos sem backup ao trocar para perfis vazios e resolve IDs `.pmm.json`.
- **Roteamento Multi-Híbrido e PalSchema ("Palvolve")**: Preserva subpastas `dlls/` e `Scripts/` do UE4SS e detecta `PalSchema/mods/<pasta>` dinamicamente.
- **FOMOD Multi-Etapa `Recommended`, `SelectAtMostOne` e i18n**: Preserva escolhas `Recommended` entre etapas, permite desmarcar `SelectAtMostOne` e traduz a UI do assistente.
- **Miniatura `nxm://` e Toast Falso ao Cancelar**: Encaminha a capa do mod em downloads `nxm://` e corrige o aviso falso de sucesso ao cancelar.
- **Detecção Falsa de PAK Desatualizado e `source_zip`**: Preserva `source_zip` em atualizações e instalações da biblioteca.
- **PAKs Complementares em Mods Híbridos ("Pal Work Priority")**: Roteia arquivos `.pak` complementares para `LogicMods/` quando a regra só declara UE4SS.

---

## [1.7.3] - 2026-10-10

### Added
- **Suite de Diagnóstico Forense Crash Doctor**: Aba de diagnóstico integrada na suíte de Verificação com interceptação de falhas em tempo real, analisador binário de minidespejos (`.dmp`) em Rust puro, extração de asserções da Unreal Engine, tokenização de quadros da pilha de chamadas com erro, inspeção de memória dos módulos carregados e classificação de alto nível da origem do incidente (`pak_mod`, `ue4ss`, `game_engine`, `out_of_memory`, `directx`, `overlay`).
- **Hub Centralizado de Atalhos de Teclado**: Subsistema modular de atalhos com fonte única de verdade (`src/features/shortcuts/`) com painel interativo de configuração nas Configurações, gravação de combinações de teclas, detecção de conflitos, redefinições individuais e globais, e emblemas dinâmicos de atalhos refletidos em todos os menus de contexto de clique direito.
- **Estúdio de Temas e Personalização Dinâmica**: Suíte de personalização com paleta de 16 cores e reflexo visual CSS em tempo real, importação/exportação de arquivos `.pmmtheme.json`, sincronização automática de temas com o editor de código Monaco (`pmm-dark`, `pmm-light`, `pmm-custom`) e ajustador visual interativo de enquadramento para marcas d'água no aplicativo, barra lateral e editor.
- **Detecção Automática de Caminhos do Jogo em Várias Unidades**: Verificador reativo que detecta instalações do Palworld em todas as letras de unidade (Steam `libraryfolders.vdf` e Xbox Game Pass) com validação de caminho em tempo real e botão de detecção automática com 1 clique nas Configurações.
- **Recuperação Rápida de Instantâneos Limpos no Save Health Doctor**: Detecção automática de capturas de estado limpas anteriores a mods, com ação de restauração em 1 clique diretamente no inspetor de riscos.
- **Salto Direto por ID ou URL do Nexus**: Instalação e descoberta diretas colando IDs numéricos de mods do Nexus ou links de mods na busca do Descobrir ou no menu de contexto de clique direito de Mods.

### Changed
- **Modernização com Ícones Vetoriais**: Substituição de todos os emojis unicode simples e símbolos provisórios nas telas, barras de navegação, modais, barras de status e menus de contexto por ícones vetoriais SVG limpos que herdam as cores tipográficas do tema.
- **Renovação do Assistente de Instalação FOMOD**: Assistente reprojetado com tokens de design do tema, opções alinhadas no topo, cartões de pré-visualização de variantes de 110×75px com visualizador em lightbox e linha do tempo lateral passo a passo.
- **Preservação de Configurações de Usuário em Tempo de Execução**: As atualizações de mods agora reconhecem, capturam e mantêm automaticamente os arquivos de configuração gerados pelo usuário (`.ini`, `.cfg`, `.toml`, `.yaml`, `.lua` e pastas de armazenamento persistente) em vez de descartá-los como arquivos obsoletos.
- **Contraste e Superfícies do Tema Claro**: Estilo do modo claro totalmente aprimorado com superfícies de cartão elevadas, bordas de alto contraste, tipografia compatível com as normas WCAG e injeção antecipada do tema na tela de inicialização para evitar cintilações ao abrir o app.

### Fixed
- **Falso Status "CANCELADO" na Fila de Download**: Solucionada a sobreposição de retornos de chamada nos modais de instalação e na sincronização de conclusão de FOMOD que anteriormente marcava downloads bem-sucedidos como cancelados.
- **Coexistência de Múltiplos Arquivos do Nexus**: Corrigidas colisões ao instalar múltiplos downloads opcionais da mesma página de mod do Nexus, garantindo que os arquivos coexistam de forma independente sem sobrescrever arquivos irmãos.
- **Restauração de Instantâneos no Save Health Doctor**: A restauração de instantâneos agora recupera completamente `Level.sav`, `LocalData.sav`, `LevelMeta.sav` e o diretório completo de personagens `Players/`, prevenindo a dessincronização de inventário e de guildas.
- **Segurança em Estruturas Polimórficas de MapObject**: Protegidos os modelos de atores de nível na Unreal Engine 5 contra patches de bytes inválidos, prevenindo erros de mundos corrompidos em estruturas de mods desinstalados.
- **Preservação de Estado no Painel de Detalhes**: Alternar o estado ativado de um mod ou de componentes individuais `.pak` na aba Técnica preserva a aba ativa e a posição de rolagem em vez de reiniciar para a aba Informações.
- **Ferramenta de Busca no Editor de Configurações**: Corrigido o funcionamento de `Ctrl+F` e da opção Localizar no menu de contexto dentro do editor de scripts e configurações do Monaco.

---

## [1.7.2] - 2026-09-22

### Added
- **Assistente Interativo de Instalação FOMOD**: Assistente modular passo a passo com pré-visualizações de imagens, memória de escolhas no estilo MO2 para atualizações e reinstalações (`🟢 PREVIAMENTE SELECIONADO`), dedução retroativa de opções a partir do disco, suporte a múltiplas codificações (UTF-16LE/BE, UTF-8 BOM) e versionamento por consenso de três fontes.
- **Compartilhamento Seguro de Perfis em Conformidade com os Termos (`.pmmprofile`)**: Exportação leve de perfis compartilhando apenas metadados de mods, ordem de carregamento e diferenças de configuração do usuário, sem redistribuir binários de terceiros. Inclui um solucionador de mods ausentes com links diretos de download e assistente flutuante de aplicação automática.
- **Ponte com o Steam Workshop ("Mods Artificiais de Workshop")**: Registre mods locais e do Nexus diretamente no menu nativo do Steam Workshop dentro do Palworld (`Mods/PalModSettings.ini`).
- **Integração Direta com Nexus Mods**: Apoie (Endorse), acompanhe e gerencie mods diretamente pelo aplicativo com cache local instantâneo e novas abas de filtro na biblioteca para mods acompanhados e apoiados.
- **Doctor de Saúde de Saves e Verificador Profundo GVAS**: Validação estrutural de jogos salvos contra catálogos compilados da engine para detectar parâmetros corrompidos, bases órfãs e referências ausentes, com reparo atômico de mundos e restauração de backups em 1 clique.
- **Visualizador de Registros do UE4SS em Tempo Real**: Visualizador de registros com transmissão ao vivo e filtragem por nível de gravidade (`info`, `warning`, `error`, `crash`, `mod`), busca integrada, numeração de linhas e salto direto para o editor de código.
- **Escala Dinâmica Nativa da Interface (100% Zero-Zoom)**: Escala proporcional e fluida (`--ui-scale`) em todas as telas, caixas de diálogo e editor Monaco com controle deslizante nas Configurações (85%–140%) e atalhos universais (`Ctrl +`, `Ctrl -`, `Ctrl 0`).
- **Ponte entre Escaneador de Conflitos e Editor Monaco**: Diagnósticos de verificação exibidos diretamente no painel de Problemas do Monaco, com correções no editor resolvendo avisos do verificador em tempo real e backups imutáveis (`.bak`).
- **Processo Headless em Segundo Plano (`--pmm-worker`)**: Processo dedicado para tarefas pesadas, como varredura profunda de saves e sanitização, mantendo a interface 100% responsiva.
- **Ação de Reinstalar Mod no Menu de Contexto**: Reinstalação com 1 clique a partir da biblioteca local para reiniciar facilmente assistentes FOMOD ou restaurar mods ao estado original.

### Changed
- **Pipeline de Atualização com Limpeza Profunda (Clean-Slate)**: Criação automática de instantâneos das configurações do usuário e limpeza de arquivos obsoletos ou renomeados do disco ao atualizar mods baseados em diretórios (UE4SS e PalSchema), evitando conflitos de esquemas duplicados.
- **Resolução Dinâmica de Recursos sem Recompilação**: Resolução de catálogos e mapeamentos da engine diretamente a partir de manifestos e descoberta em disco sem identificadores de compilação fixos no código.
- **Otimização do AppImage para Linux**: AppImages do Linux recompilados com compressão Zstandard (zstd) e remoção de bibliotecas multimídia redundantes para um pacote consideravelmente mais leve.
- **Barras de Rolagem Aprimoradas**: Barras de rolagem verticais mais largas com controles semitransparentes de alto contraste nos temas escuro e claro.
- **Registro Detalhado ao Iniciar Mods Ativos**: Inicialização do Palworld registrando no `palmodmanager.log` e no console uma lista exaustiva e numerada dos mods ativos, versões e tipos.

### Fixed
- **Conflitos de Mods com Mesmo ID do Nexus**: Corrigida a detecção de falsos conflitos que impedia a instalação sequencial e reativação de mods com múltiplos arquivos compartilhando a mesma página do Nexus através de verificação física no disco.
- **Arquivos de Configuração Órfãos na Atualização**: Remoção limpa de configurações antigas do disco e dos instantâneos quando uma nova versão deixa de incluir determinados arquivos de configuração (ex.: SmartPause 1.3.14).
- **Arquivos Internos do PalSchema Classificados como Configurações**: Exclusão de arquivos `.json` e `.jsonc` internos de blueprints e tabelas dentro das pastas do PalSchema do arquivamento de configurações e alertas de diferenças.
- **Estabilidade Multiplataforma no Linux e SteamOS**: Substituição de padrões de busca com barras invertidas do Windows por caminhos universais, eliminando falhas de inicialização no Linux (Issue #12), correção da inicialização de jogos fora do Windows via URI oficial `steam://run/1623730` e desacoplamento do `LD_LIBRARY_PATH`.
- **Diretório Aninhado `Content\` no Xbox Game Pass**: Descoberta da raiz do jogo tratando automaticamente layouts do Microsoft Store (`Palworld\Content\Pal\...`).
- **Reversão na Biblioteca e Retenção de Metadados**: Impedido que a versão mais recente da API do Nexus sobrescrevesse versões de reversão escolhidas pelo usuário, e evitado que textos vazios apagassem miniaturas, autores e descrições.
- **Sincronização de Perfis com PalSchema**: Corrigido falso status de não instalado `PalSchema ✕` ao alternar perfis por meio de sincronização orientada ao cofre e verificações em tempo de execução.
- **Truncamento de Erros no Visualizador do UE4SS**: Arquivos de registro grandes (>2000 linhas) não descartam mais erros iniciais de inicialização ou falhas críticas durante o truncamento.
- **Falsas Alertas de Alterações Não Salvas no Monaco**: Buffers de arquivos mapeados com chaves compostas `modId::filePath` e descarte de buffers ao desinstalar mods, eliminando alertas incorretos de alterações pendentes.
- **Posicionamento da Bandeja Flutuante de Downloads**: Reposicionamento da bandeja flutuante de downloads NXM no canto inferior esquerdo, mantendo acessíveis os botões Salvar e Reverter no Monaco.
- **Segurança contra CSRF no OAuth**: Reforçada a recepção de autenticação do Nexus OAuth com validação estrita do parâmetro de estado anti-CSRF (`state`).
- **Detecção Segura de Hooks**: Aprimorado o verificador de hooks para reconhecer funções defensivas em Lua (`safeRegisterHook`, `safeNotifyOnNewObject`) sem gerar falsos positivos.

---

## [1.7.1] - 2026-09-09

### Added
- **Pak Tweaker e Editor Binário de Recursos no Local**: Inspecione e edite propriedades compiladas da Unreal Engine e células de DataTables diretamente dentro de pacotes `.pak` de mods sem ferramentas externas.
  - **Backups de Segurança Intactos**: Cria automaticamente uma cópia limpa `.original.bak` antes da primeira modificação, garantindo restauração com 1 clique.
  - **Grade Interativa de Visualização de DataTables**: Aba dedicada que exibe estatísticas de itens, taxas de obtenção e atributos de pals em uma tabela pesquisável com edição de células (`✏️`).
  - **Comparador em Tempo Real de Blueprints CDO**: Tabela com 5 colunas exibindo Nome da Propriedade, Tipo, Valor Padrão do Jogo, Valor do Mod e botão para restaurar ao original.
  - **Barra de Filtragem com 3 Modos**: Alterne instantaneamente entre `[ 🎯 Ajustes Editáveis ]`, `[ ⚡ Todas as Diferenças ]` e `[ 📋 Todas as Propriedades ]`.
- **Central de Recursos de Desenvolvimento da Engine**: Nova aba nas Configurações `🛠️ Recursos de Desenvolvedor` com painel unificado para Mapeamentos Unreal (`.usmap`), cabeçalhos C++ do SDK (`Pal.hpp`), mapeamentos de propriedades (`.jmap`) e ferramentas de despejo.
- **Isolamento da Biblioteca de Mods por Perfil**: A Biblioteca Local agora respeita estritamente o perfil selecionado. Mods instalados em outros perfis aparecem como "Não Instalados" com botão ativo de "Instalar no Perfil".
- **Aprimoramentos na Integração com o Steam Workshop**:
  - Cartões da biblioteca do Workshop exibem versões reais extraídas de `Info.json` em vez de "desconhecido".
  - Exibição de status por perfil com botões dedicados de "Instalar no Perfil" e "Remover do Perfil" (🗑️).
  - Remoção segura desvincula mods do perfil ativo sem apagar os arquivos baixados pelo Steam.
  - Compatibilidade com o Workshop restrita ao Steam (desativada no Xbox / Game Pass).
- **Editor de Código Monaco com Sugestões Inteligentes**: Editor integrado com preenchimento automático para C++ do Palworld, Blueprints do jogo (>20.000 classes), DataTables do PalSchema (423 tabelas, 149 mil linhas), painel de diagnósticos, correções rápidas em 1 clique e criação de arquivos/pastas.
- **Anotações Personalizadas em Mods**: Escreva e guarde notas pessoais, lembretes de ordem e atalhos diretamente em qualquer cartão de mod pelo painel de detalhes ou menu de contexto.
- **Modo Duplo de Ativação para UE4SS**: Escolha entre isolamento por pastas (`enabled.txt`) e controle direto por `mods.txt`.
- **Explorador de Reflexão USMAP**: Navegue por estruturas, classes, enums e propriedades da engine no Inspetor de Banco de Dados (`🗄 DB`).
- **Gerenciador de SDK em C++**: Gerencie e indexe cabeçalhos do SDK nas Configurações com sincronização na nuvem e importação de pastas locais.
- **Ferramentas de Mitigação de Conflitos e Atalhos**: Ações em 1 clique para desativar ou editar em cartões de conflito e detecção inteligente de sobreposição de atalhos.
- **Melhorias no Empacotador de Mods**: Lista hierárquica em árvore de arquivos, predefinição para pastas do Vortex e empacotamento duplo para Steam e Xbox.
- **Localização Completa em 6 Idiomas**: Tradução integral de todas as novas ferramentas, menus e opções do editor.

### Changed
- **Área de Trabalho e Desempenho do Editor**: Área em tela cheia com atalhos de teclado nativos (`Ctrl + S`, `Shift + Alt + F`) e transição imediata entre mods.
- **Desempenho do Banco de Dados e USMAP**: Consultas muito mais rápidas, menor consumo de memória e rolagem suave.
- **Tratamento Não Destrutivo do `mods.txt`**: Preservação de comentários e ordens manuais durante a sincronização de perfis.
- **Modularização do Código**: Subdivisão de subsistemas centrais em módulos limpos e testáveis.

### Fixed
- **Navegação Precisa por Linhas**: O botão "Editar" ou "Visualizar" nos diagnósticos salta diretamente para a linha exata do script.
- **Modal de Detalhes do Nexus**: Corrigida a falta de resposta ao clicar em "Atualizar Mod" em mods instalados.
- **Reflexão da Engine e Diagnósticos de Hooks**: Melhorada a interpretação de métodos C++ e removidos avisos de falsos positivos em Blueprints.
- **Estabilidade do Steam Workshop e Perfis**: Corrigidas contagens zeradas, sincronização em `PalModSettings.ini` e persistência de estados.
- **Tratamento de Arquivos e Roteamento**: Corrigidos erros na instalação de arquivos `.7z`/`.rar` e direcionamento incorreto em mods Híbridos e Altermatic.
- **Readição Automática do Workshop**: Evitado que varreduras em segundo plano reincluíssem mods de Workshop desvinculados.
- **Interface e Traduções**: Ajustados rótulos de seleção em lote e corrigidas chaves de tradução ausentes.

---

## [1.7.0] - 2026-08-31

### Added
- **Suporte Completo a Altermatic e UniPalUI**: Compatibilidade nativa com mods de substituição em tempo de execução no Altermatic e UniPalUI, direcionando arquivos `.pak` para `~mods/` e configurações para `SwapJSON/`, gerenciando ativação/desativação por perfil e mantendo `_LoadList.json` sincronizado.
- **Cofre de Backups de Mundos PMM**: Gerencie e restaure cópias de segurança de mundos com recuperação segura em 1 clique.
- **Pacotes de Perfis Cooperativos**: Exporte e importe configurações completas com dependências em um único arquivo `.zip` / `.pmmprofile`.
- **Mesclagem de Configurações e Comparador de Backups**: Comparação visual lado a lado com mesclagem inteligente que preserva ajustes personalizados em atualizações.
- **Cofre de Versões de Dependências**: Arquive e reverta versões do UE4SS e PalSchema com 1 clique preservando as configurações dos mods.
- **Motor PMM-Core**: Framework reativo de alta performance com elementos tipados no DOM e respostas instantâneas na interface.
- **Velocidade de Download e Tempo Estimado**: Indicador em tempo real de velocidade (`⚡ MB/s`) e tempo restante na fila do Nexus.
- **Save Health Doctor**: Detecção e limpeza de classes órfãs para corrigir falhas de carregamento com inspetor de configurações do mundo.
- **Inspetor Profundo de Paks e UAssets**: Leitura em Rust puro de arquivos `.pak`, `.uasset` / `.uexp` e ativos binários.
- **Inspetor de Texturas na GPU**: Visualize texturas e imagens diretamente no app com filtros de canais e exportação em PNG.
- **Reversão de Mods na Biblioteca**: Mantenha versões baixadas anteriores para desfazer atualizações a qualquer momento.
- **Emblemas de Criador do Nexus**: Emblema de autor do mod e contadores acumulados de downloads.
- **Editor de Código Aprimorado**: Indentação automática, contador de linhas/colunas e realce de sintaxe em múltiplos formatos.
- **Mapeamentos de Esquema da Unreal Engine (.usmap)**: Analisador de USMAP v4 em Rust puro com sincronização via GitHub e decodificação de DataTables com detecção offline do Steam ACF.
- **Gerador Manual de Patches de Compatibilidade (Beta)**: Resolução de colisões de arquivos `.pak` selecionando os arquivos vencedores e gerando patches prioritários unificados (`zzz_PMM_Patch_*_P.pak`) via `repak` e `retoc` nativos.
- **Verificador de Conflitos e Colisões**: Detecção multicamadas de colisões entre arquivos Pak, tabelas PalSchema e hooks em Lua.
- **Compatibilidade com Xbox Game Pass (IoStore)**: Detecção e conversão integrada de IoStore (`.utoc`/`.ucas`).
- **Modos de Inicialização de Pastas Virtuais**: Comportamento configurável ao iniciar (Expandidas, Recolhidas, Lembrar).

### Changed
- **Troca de Perfis Assíncrona sem Congelamentos**: Troca imediata de perfis com atalhos NTFS hard-link em segundo plano sem travar a interface.
- **Inicialização Mais Ágil**: Inicialização simplificada sem atrasos por revarreduras.
- **Base de Código Modular**: Divisão de arquivos extensos em módulos organizados por responsabilidade.
- **Configurações Imediatas**: Ajustes na interface aplicados na hora sem necessidade de recarregar.
- **Interface Mais Enxuta**: Disposição compacta para cartões do instalador e listas de mundos.
- **Logs Estruturados**: Padronização de registros em camada dupla no frontend e backend.

### Fixed
- **Sobrecargas no Monitor de Arquivos**: Observadores de arquivos pausados durante trocas de perfil para evitar varreduras duplicadas.
- **Checagem de Atualizações do UE4SS**: Corrigida a identificação de datas em versões do GitHub com novos binários.
- **Camadas de Modais**: Corrigidas mensagens de alerta que surgiam atrás de modais abertos.
- **Otimização do Banco de Dados**: Eliminação de gravações desnecessárias no disco quando os metadatos não mudam.
- **Chaves de Tradução**: Revisão e correção de chaves ausentes ou repetidas.

---

### 💬 Comunidade e Suporte
Precisa de ajuda, deseja relatar um problema ou sugerir uma novidade? Participe da nossa comunidade oficial no Discord:
* **Comunidade no Discord:** [Entrar no Servidor do Discord (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)
* **Apoie o Projeto:** [Pague um café no Ko-fi](https://ko-fi.com/olivo28) *(ou entre em contato no Discord para Binance Pay QR)*

---

### 📦 Instruções de Instalação

Você pode escolher entre a versão portátil ou o instalador completo:

*   **Versão Portátil:** Baixe `palmodmanager.exe`. Você pode colocá-lo em qualquer pasta e executá-lo diretamente sem instalação.
*   **Versão com Instalador:** Baixe `PalModManager_1.7.4_x64-setup.exe` e siga as instruções do assistente para instalar o aplicativo no seu computador.
