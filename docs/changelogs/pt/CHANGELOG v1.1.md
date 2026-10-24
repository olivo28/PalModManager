# Registro de Alterações

Todas as alterações notáveis deste projeto serão documentadas neste arquivo.

## [1.1.1] - 2026-07-31

### Corregido
- **Roteamento Inteligente de Mods por Estrutura**: Descoberta dinâmica de assinaturas de pastas (detecção de scripts `.lua`/pasta `Scripts` para UE4SS, e arquivos `.json`/pastas `pals`/`enums`/`translations`/`raw` para PalSchema) para direcionar os arquivos para as pastas corretas. Corrige a instalação de mods em pastas não padronizadas.
- **Congelamento no Diálogo de Instalação**: Corrigido um TypeError silencioso em JavaScript na verificação de dependências que travava o botão de instalação.
- **Tempo Limite de Requisições de Rede**: Adicionado tempo limite de 10 segundos às chamadas da API do Nexus para prevenir travamentos por conexões lentas.

---

## [1.1.0] - 2026-07-31

### Adicionado
- **Instância Única do Aplicativo**: Plugin de instância única do Tauri para evitar a execução de múltiplas janelas, restaurando e focando a janela ativa se outra for aberta.
- **Detecção de Plataforma Steam / Xbox GDK**: Detecção automática da versão do Palworld (Steam ou Xbox WinGDK) e ajuste correto de caminhos de instalação.
- **Instalador de Dependências por Ordem de Prioridade**: Download e instalação automática de dependências na sequência correta (UE4SS sempre primeiro, seguido pelo PalSchema).
- **Instalação Automática de Dependências na Restauração**: A restauração de um backup ZIP com mods de UE4SS ou PalSchema verifica dependências faltantes e solicita a instalação antes de prosseguir.
- **Backup e Restauração de Mods**: Botões para criar e restaurar backups estruturados em ZIP (`UE4SS/`, `PalSchema/`, `Paks/`, `LogicMods/`) com nome e data automáticos.
- **Importação Automática de Mods Pré-instalados**: Detecção e registro automático de mods existentes no primeiro início ou varredura, adicionando-os ao perfil ativo.

### Corregido
- **Ativação de Mods Opcionais e Complementares**: Corrigido problema onde instalar um mod principal e arquivos opcionais impedia alternar cada um individualmente.
- **Extração de Mods Híbridos Multidestino**: Suporte aperfeiçoado para arquivos compactados contendo diretórios para múltiplos destinos simultâneos.
- **Caminho de Instalação do UE4SS no Xbox GDK**: Resolvido erro onde a reinstalação do UE4SS em versões do Game Pass apontava incorretamente para caminhos da Steam (`Pal/Binaries/Win64`).
- **Sincronização e Persistência de Perfis**: As varreduras agora salvam imediatamente as configurações no arquivo `profile.json` do perfil ativo no disco.
- **Atualização dos Selos em Tempo Real**: Corrigida a diferenciação de maiúsculas e minúsculas para que os selos de `UE4SS` e `PalSchema` acendam em verde imediatamente após a instalação.

---

### 💬 Comunidade e Suporte
Precisa de ajuda, deseja relatar um bug ou sugerir um novo recurso? Junte-se à nossa comunidade oficial no Discord:
* **Comunidade no Discord:** [Entrar no Servidor do Discord (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)

---

### 📦 Instruções de Instalação

Você pode escolher entre a versão portátil ou o instalador completo:

*   **Versão Portátil:** Baixe `palmodmanager.exe`. Você pode colocá-lo em qualquer pasta e executá-lo diretamente sem instalação prévia.
*   **Versão com Instalador:** Baixe `PalModManager_1.1.1_x64-setup.exe` e siga o assistente de instalação para instalar o aplicativo no seu sistema.
