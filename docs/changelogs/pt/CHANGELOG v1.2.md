# Registro de Alterações

Todas as alterações notáveis deste projeto serão documentadas neste arquivo.

## [1.2.2] - Hotfixes

### Adicionado
- **Pastas de Acesso Rápido**: Adicionados botões no painel de Configurações para abrir rapidamente as pastas `~mods`, `LogicMods` e `UE4SS/Mods` do Palworld, bem como o armazenamento base e a pasta do perfil ativo no explorador de arquivos.

### Corrigido
- **Seleção de Destino de Pak**: Corrigido erro onde o destino Pak selecionado (ex.: `LogicMods` vs `~mods`) era desconsiderado para mods `Híbridos` devido à destruição prematura do elemento DOM antes da leitura do valor.
- **Persistência do Selo de Atualizações**: Resolvido bug onde a atualização de um mod não gravava adequadamente o cache `.nexus.json` e o arquivo `.pmm.json`, mantendo o selo "Atualização disponível" visível após varreduras completas.

### Removido
- **Chaves de API do NexusMods**: Removido completamente o suporte e uso de chaves de API do NexusMods.

---

## [1.2.1] - Hotfixes

### Adicionado
- **Seletor de Destino Pak para Mods Híbridos**: Adicionado seletor na janela de instalação para definir onde arquivos `.pak` de mods híbridos são instalados (`~mods` ou `LogicMods`).
- **Limpeza de Perfil (Limpar Perfil)**: Adicionado botão "Limpar" ao gerenciador de perfis para apagar todos os arquivos, configurações e listas de mods de um perfil sem excluir o perfil em si.
- **Visualização em Lista Detalhada (Estilo Explorador)**: Visualização compacta alternativa com colunas para Nome, Status, Tipo, Versão, Caminho, Arquivos Extras e Data, com ordenação interativa por cabeçalhos.
- **Redirecionamento e Migração de Armazenamento**: Opção nas Configurações para definir onde banco de dados, perfis e biblioteca são salvos (AppData padrão, pasta portátil ou diretório personalizado) com migração automática.
- **Renomeação e Migração Automática do Banco de Dados**: Banco de dados renomeado para `pmm_database.db`, com migração automática e transparente de arquivos legados `mod-manager.db`.

### Modificado
- **Ajuste de Layout do Gerenciador de Perfis**: Aumento da largura da janela para 480px para acomodar botões de ação de forma espaçada e limpa.

### Corrigido
- **Falsos Positivos de Dependências**: Corrigido aviso indevido de "PalSchema ausente" ao instalar mods padrão contendo arquivos JSON de metadatos (como `modinfo.json`).
- **Precisão na Detecção do PalSchema**: Detecção restrita a pastas de configuração padrão (`pals/`, `spawns/`, `items/`), evitando classificações incorretas.
- **Limpeza na Busca**: Pastas virtuais vazias não são mais renderizadas quando há uma pesquisa ativa no painel.
- **Cartões Duplicados em Atualizações**: Corrigida a duplicação de cartões durante varreduras ao atualizar mods híbridos ou arquivos com identificadores de versão no nome do arquivo.
- **Filtro de Pastas de Plataforma**: O instalador agora descarta pastas wrapper (`(STEAM)`, `(XBOX)`, `Win64`, `WinGDK`) de acordo com a plataforma ativa do jogo.
- **Suporte a Mods DLL em C++**: Detecção aprimorada para identificar mods do UE4SS estruturados apenas com `.dll` sem scripts `.lua`.
- **Alternância de Mods Nativos do UE4SS**: Resolvido erro que impedia a atualização correta do arquivo `mods.txt` ao ativar ou desativar mods nativos.

---

## [1.2.0]

### Adicionado
- **Suporte a Arquivos .7z**: Suporte nativo à instalação de mods no formato `.7z`, tanto via arrastar e soltar quanto por caixas de diálogo.
- **Compatibilidade com Linux**: Compilação e execução nativa no Linux, com persistência padrão em `~/.local/share/PalModManager`.
- **Numeração de Linhas no Editor**: Adicionada calha com numeração de linhas à esquerda do editor de configurações, sincronizada com a rolagem vertical.
- **Navegação de Mods Híbridos no Editor**: Suporte à navegação e edição simultânea de arquivos das pastas do UE4SS e PalSchema sob raízes separadas.
- **Clonagem de Perfis**: Botão "Clonar" para duplicar perfis inteiros com suas listas de mods e arquivos salvos.
- **Pastas Virtuais de Mods (Estilo Explorador)**: Pastas virtuais na grade para organizar mods, com navegação por migalhas de pão e menu de contexto completo.

### Modificado
- **Interação com Cartões de Mods**: Comportamento inspirado no Explorador de Arquivos:
  - **Clique Único**: Seleciona ou desseleciona cartões (com suporte a seleção múltipla e arrasto).
  - **Duplo Clique**: Abre os detalhes do mod ou entra na pasta virtual correspondente.

### Corregido
- **Estabilidade do Editor com Mods Híbridos**: O editor agora ignora com segurança arquivos binários `.pak`, evitando erros de carregamento.
- **Melhorias de Experiência no Editor**: Barra de pesquisa flutuante que não bloqueia o código, correção de foco de digitação, aprimoramento no destaque de sintaxe e abertura padrão de `.md` em modo edição.
- **Detecção Simplificada do Jogo**: Substituição de chamadas inseguras por verificação multiplataforma estável.
- **Fluxo de Atualização de Mods**: Correção na substituição de arquivos em atualizações, preservando os estados de ativação.
- **Nomes Padronizados de Mods**: Sugestões de nomes com base no arquivo ZIP e suporte a metadatos do Nexus.
- **Suporte a Arquivos JSONC**: Remoção de erros ao salvar arquivos `.jsonc` com comentários.

---

### 💬 Comunidade e Suporte
Precisa de ajuda, deseja relatar um bug ou sugerir um novo recurso? Junte-se à nossa comunidade oficial no Discord:
* **Comunidade no Discord:** [Entrar no Servidor do Discord (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)

---

### 📦 Instruções de Instalação

Você pode escolher entre a versão portátil ou o instalador completo:

*   **Versão Portátil:** Baixe `palmodmanager.exe`. Você pode colocá-lo em qualquer pasta e executá-lo diretamente sem instalação prévia.
*   **Versão com Instalador:** Baixe `PalModManager_1.2.2_x64-setup.exe` e siga o assistente de instalação para instalar o aplicativo no seu sistema.
