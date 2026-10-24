# Registro de Alterações

Todas as alterações notáveis deste projeto serão documentadas neste arquivo.

## [1.5.1] - 2026-08-17

Este hotfix corrige vários problemas relatados na v1.5.0, melhora a estabilidade geral e introduz uma solução alternativa para o atraso nas atualizações da Oficina Steam (Steam Workshop). Em vez de cancelar a inscrição e se reinscrever manualmente nos mods, o PMM agora consulta a API Web da Steam para verificar os registros de data e hora online e permite acionar a verificação de integridade dos arquivos da Steam diretamente para forçar downloads pendentes (bloqueando com segurança o botão Jogar por 2 minutos enquanto a Steam conclui em segundo plano).

### Adicionado
- **Suporte Multilíngue (i18n)**: Integração de 6 idiomas nativos (English, Español, Português, 简体中文, 日本語, 한국어) com detecção automática e troca dinâmica em tempo real.
- **Arrastar e Soltar Vários Cartões**: Selecione e mova múltiplos cartões de mods simultaneamente para pastas ou para a raiz.
- **Modal Sobre e Legal**: Novo modal informativo acessível pelo logotipo da barra lateral com licenças, créditos e termos.
- **Identidade Visual Oficial**: Logotipo oficial do PMM integrado em todo o aplicativo, barra de tarefas e bandeja do sistema.
- **Backup de Segurança Automático ao Iniciar**: O PMM cria automaticamente um backup com registro de data e hora das dependências do jogo (binários e configurações do UE4SS / PalSchema) na inicialização para evitar corrupção de arquivos.
- **Verificação Pré-Execução de Dependências**: A inicialização do jogo verifica a integridade do UE4SS e PalSchema antes de abrir.
- **Suporte a Mods Híbridos Desativados**: Rastreamento persistente de estado para mods híbridos desativados entre sessões.
- **Atualizações e Validação da Oficina Steam**: Verificações online de registros de data e hora e acionamento direto de verificação de arquivos da Steam para forçar downloads pendentes.
- **Menus de Contexto de Biblioteca Separados**: Ações distintas e verificadores de atualização dedicados para as abas Biblioteca Local e Oficina.

### Modificado
- **Arrastar e Soltar por Ponteiro**: Reformulação completa da mecânica de arrasto usando captura de ponteiro para evitar conflitos de soltura com o navegador.
- **Layout do Instalador**: Rótulos compactos para o alternador de modo e dimensionamento responsivo nos diálogos de instalação.
- **Clonagem de Perfis**: Duplicação completa incluindo estados de mods desativados e capturas de configurações.

### Corrigido
- **Congelamento ao Instalar da Biblioteca**: Corrigido erro de referência DOM ao instalar mods a partir da biblioteca local.
- **Force Load Order do PalSchema**: Resolvida a criação duplicada de junções NTFS e a limpeza de junções residuais.
- **Limpeza de Armazenamento**: Limpeza adequada de diretórios residuais de armazenamento ao remover mods PalSchema ou Híbridos.
- **Implantação de Dependências da Oficina**: Corrigida a substituição de arquivos para dependências atualizadas da Oficina em pastas do jogo.
- **Polimento Geral**: Corrigido o flash escuro na inicialização da janela, vazamentos de isolamento entre perfis e notificações duplicadas.

---

## [1.5.0] - 2026-08-13

### Adicionado
- **Sistema de Arquivos Reativo em Tempo Real**: Observador de alto desempenho (`notify`) monitorando todas as pastas de mods (`Mods`, `Paks`, `PalSchema`, `NativeMods`, `mods-library`).
- **Editor de Configuração com Recarga em Tempo Real**: Recarrega arquivos automaticamente em tempo real quando modificados externamente (ex.: no VS Code ou Bloco de Notas) e atualiza o destaque de sintaxe.
- **Atualização Dinâmica da Árvore de Arquivos**: Criação, exclusão e renomeação de arquivos fora do PMM atualizam imediatamente a árvore do editor.
- **Integração com a Oficina Steam**: Varredura nativa, gerenciamento e integração com `PalModSettings.ini` para mods da Oficina Steam (`NativeMods`).
- **Alertas e Selos de Novos Mods**: Notificações em tempo real e selos animados `✨ NOVO` exibidos em mods recém-inscritos durante seus primeiros 10 minutos.
- **Notificações de Atualização Automática**: Observador em segundo plano alerta quando a Steam baixa atualizações para mods inscritos.
- **Atualizações Seguras da Oficina**: Ação de atualização com um clique e mesclagem inteligente de configurações para preservar ajustes personalizados.
- **Cartões de Mods Unificados**: Múltiplas versões do mesmo mod são consolidadas em um único cartão com menu suspenso de versões interativo (`v1.4`, `v1.3`, `v1.2`).
- **Ações e Selos Dinâmicos**: Transições instantâneas de botões (`Instalar`, `Atualizar`, `Reverter`, `Reinstalar`) e selos de status de acordo com a versão selecionada.
- **Exclusão Seletiva na Biblioteca**: O botão `✕` remove apenas o arquivo compactado da versão selecionada sem excluir os demais.
- **Selos de Atualização Local**: A aba Mods detecta se existe uma versão mais recente na biblioteca local e exibe o selo `▲ Atualizar (vX.X)`.
- **Atualização Local em Um Clique**: Clique com o botão direito `⚡ Atualizar Mod (vX.X)` para aplicar arquivos locais instantaneamente sem baixar novamente.
- **Confirmação ao Instalar Dependências**: Confirmações de segurança antes de baixar ou atualizar o UE4SS ou PalSchema para evitar cliques acidentais.
- **Alternador de Modo Persistente**: Alternador interativo `[ Atualizar ] | [ Instalar como Novo ]` no modal de instalação.

### Modificado
- **Modularização do Código**: Grande refatoração arquitetural dividindo exibições do frontend e comandos do backend em subsistemas modulares de domínio para inicialização mais rápida e estabilidade.

### Corrigido
- **Sincronização da Biblioteca**: Atualização instantânea do status da biblioteca na instalação e correção de desajuste de seleção em operações em lote.

---

### 💬 Comunidade e Suporte
Precisa de ajuda, deseja relatar um bug ou sugerir um novo recurso? Junte-se à nossa comunidade oficial no Discord:
* **Comunidade no Discord:** [Entrar no Servidor do Discord (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)

---

### 📦 Instruções de Instalação

Você pode escolher entre a versão portátil ou o instalador completo:

*   **Versão Portátil:** Baixe `palmodmanager.exe`. Você pode colocá-lo em qualquer pasta e executá-lo diretamente sem instalação prévia.
*   **Versão com Instalador:** Baixe `PalModManager_1.5.1_x64-setup.exe` e siga o assistente de instalação para instalar o aplicativo no seu sistema.
