# Registro de Alterações

Todas as alterações notáveis deste projeto serão documentadas neste arquivo.

## [1.4.2] - 2026-08-10

### Corrigido
- **Aderência de Mods entre Perfis**: Corrigido problema onde mods persistiam e se copiavam para perfis em branco recém-criados ao trocar de perfil. A herança automática de mods escaneados foi removida do ciclo de transição para que a troca seja estritamente controlada pelas configurações do perfil.
- **Colisão de IDs do Nexus e Extensões**: Restauradas as verificações de identidade física e sobreposição de nomes de pastas ao associar IDs do Nexus. O gerenciador agora reconhece pacotes complementares e extensões (ex.: *PalPriority* e *PalPriority UI*) que compartilham a mesma página do Nexus como mods separados, em vez de sobrescrever um ao outro.
- **Atualizações Indevidas de Mods**: Resolvido o erro em que atualizar um mod sobrescrevia acidentalmente outro devido à colisão de IDs do Nexus mencionada acima.
- **Duplicação de Pastas Aninhadas na Instalação**: Alterada a busca heurística de diretórios de `position()` (esquerda para a direita) para `rposition()` (direita para a esquerda). Isso garante que mods empacotados com pastas aninhadas de mesmo nome instalem caminhos relativos limpos diretamente, sem duplicar pastas intermediárias.
- **Detecção Prioritária de Pastas em Mods Híbridos**: Reestruturadas as heurísticas de detecção para avaliar scripts LUA/DLLs primeiro. Isso garante que mods híbridos (ex.: *PalWellbeing*) priorizem o nome de sua pasta UE4SS sobre as do PalSchema (essencial para a ordem em `mods.txt`).
- **Detecção de Atualização no Instalador em Lote**: Corrigido um problema em que atualizar mods pelo instalador em lote recorria silenciosamente a uma nova instalação em vez de sobrescrever o mod existente.
- **Instalação Limpa do PalSchema com FLO**: Corrigido bug crítico onde instalar um mod PalSchema pela primeira vez com Force Load Order ativo ignorava totalmente a transferência para Storage e a criação de junções NTFS. O fluxo de instalação agora espelha exatamente o de ativação.
- **Alternadores Individuais de Preservação de Configurações**: Adicionados botões no modal de prévia de mesclagem para manter ou descartar individualmente cada configuração durante atualizações de mods.

---

## [1.4.1] - 2026-08-09

### Adicionado
- **Navegação Direta para Código no Editor**: Adicionado o botão de ação `Código` ao lado dos atalhos de teclado na visualização do scanner. Ao clicar, o Editor de Configurações integrado abre imediatamente o mod e script de destino na linha exata de registro.
- **Separação de Autoconflitos (Duplicatas Internas)**: O scanner de conflitos foi aprimorado para diferenciar colisões entre mods distintos de duplicatas internas no mesmo mod, agrupando-as em um painel retrátil dedicado.
- **Configurações e Isolamento por Perfil**: Isolamento no nível de perfil para `force_load_order_ue4ss`, `force_load_order_palschema` e `hide_native_mods`, com fallback para configurações globais.
- **Instantâneos e Restauração de mods.txt**: Backup e restauração automática do estado de `mods.txt` na troca de perfil.
- **Interface Aprimorada do Gerenciador de Perfis e Selos FLO**: Indicadores de Force Load Order (FLO) integrados diretamente aos selos de `UE4SS` e `PalSchema`, aumento das dimensões do modal e notificações dinâmicas de transição.
- **Mesclagem Inteligente de Configurações (Config Merge)**: Preserva configurações personalizadas em arquivos (`.json`, `.jsonc`, `.ini`, `.cfg`, `.txt`) durante atualizações, combinando valores modificados pelo usuário com os novos padrões.
- **Modal de Prévia de Mesclagem de Configurações**: Visualização interativa de diferenças no instalador/atualizador com detalhes das alterações: configurações preservadas (com comparação antes/depois), novas opções e parâmetros removidos.

### Corrigido
- **Exclusão de Variáveis Dinâmicas em Conflitos de Atalhos**: Prevenção de avisos falsos de conflito em atalhos que referenciam variáveis em vez de teclas estáticas.
- **Parser Robusto de JSONC/JSON**: Remoção automática de marcas de ordem de bytes (BOM) UTF-8 e desconsideração de arquivos vazios para evitar avisos genéricos de erro.
- **Varredura de Arquivos ZIP e Filtro de Folhas**: Exclusão de arquivos avulsos não relacionados (como `install.bat`) das heurísticas de seleção de raiz e correção de pastas aninhadas.
- **Prevenção de Pânico no Instalador**: Corrigido um encerramento inesperado de thread no extrator ZIP ao processar caminhos vazios ou sem nomes válidos.
- **Heurísticas Aprimoradas para Nomes e IDs do Nexus**: Algoritmos de limpeza da direita para a esquerda para identificar corretamente IDs do Nexus ignorando prefixos numéricos adicionados por usuários.
- **Limpeza do Registro de Mods Complementares**: Subpastas complementares do UE4SS são devidamente removidas de `mods.txt` quando o mod principal é desativado ou desinstalado.
- **Limpeza de Diretórios após Migração de Armazenamento**: Exclusão automática de pastas antigas de `profiles` e `mods-library` após migração de dados.
- **Limite Otimizado de Busca no Editor**: Limite de 300 correspondências em buscas no editor para evitar congelamento da interface com termos genéricos.
- **Prevenção de Arraste Involuntário no Mod Packer**: Restrição do arrastar e soltar na árvore apenas ao clique com o botão esquerdo.

---

## [1.4.0] - 2026-08-08

### Adicionado
- **Gerenciador Exclusivo de Ordem de Carregamento PalSchema (Exclusivo para Windows)**: Controle total sobre a sequência de carregamento de mods do PalSchema através de redirecionamento com **Junções NTFS** sem privilégios de administrador (UAC). Pastas físicas permanecem isoladas em `/Storage` (evitando carregamento duplicado) enquanto links ordenados (`001_`, `002_`, etc.) são criados em `/mods`.
- **Gerenciador Dinâmico de Ordem de Carregamento UE4SS**: Nova aba **Carregar** na barra lateral para organizar interativamente sequências de carregamento com arrastar e soltar.
- **Painéis Duplos Lado a Lado**: Visualização com duas colunas independentes e barras de rolagem próprias para organizar mods UE4SS e PalSchema simultaneamente.
- **Instalador Redesenhado Baseado em Metadados**: Novo analisador baseado em pacotes (`modinfo.pmm.json` / `.pmm.json`), extraindo com precisão versão, autor, descrição, ID do Nexus e rotas de mods híbridos.
- **Árvore Interativa de Prévia de Arquivos**: Visualizador em árvore expansível nos instaladores individual e em lote para inspecionar conteúdos de arquivos ZIP antes da implantação.
- **Sincronização de Transição de Estado**: Alternância automática de configurações entre `enabled.txt` e `mods.txt` ao ligar/desligar a ordem de carregamento.

### Corregido
- **Barras de Rolagem nas Telas do Scanner**: Habilitada a rolagem nos painéis de verificação de conflitos e gerenciamento de atalhos.
- **Heurísticas de Nomes de Pastas e Plataformas**: Proteção de nomes reais de diretórios contra wrappers de plataforma (`(STEAM)`, `(XBOX)`).
- **Manifesto Inteligente de Empacotamento**: O Mod Packer agora grava IDs do Nexus personalizados e gera `modinfo.pmm.json` dentro do ZIP.
- **Limpeza Abrangente ao Excluir Mods**: Exclusão de todas as ocorrências do nome da pasta em `mods.txt`.

---

### 💬 Comunidade e Suporte
Precisa de ajuda, deseja relatar um bug ou sugerir um novo recurso? Junte-se à nossa comunidade oficial no Discord:
* **Comunidade no Discord:** [Entrar no Servidor do Discord (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)

---

### 📦 Instruções de Instalação

Você pode escolher entre a versão portátil ou o instalador completo:

*   **Versão Portátil:** Baixe `palmodmanager.exe`. Você pode colocá-lo em qualquer pasta e executá-lo diretamente sem instalação prévia.
*   **Versão com Instalador:** Baixe `PalModManager_1.4.2_x64-setup.exe` e siga o assistente de instalação para instalar o aplicativo no seu sistema.
