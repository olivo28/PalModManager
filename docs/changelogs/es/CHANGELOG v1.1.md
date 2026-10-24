# Registro de Cambios

Todos los cambios notables de este proyecto se documentarán en este archivo.

## [1.1.1] - 2026-07-31

### Corregido
- **Enrutamiento Inteligente de Mods Basado en Estructura**: Detección dinámica de firmas de carpetas (detección de `.lua`/carpeta `Scripts` para UE4SS, y archivos `.json`/carpetas `pals`/`enums`/`translations`/`raw` para PalSchema) para dirigir cada archivo a su carpeta de destino correcta. Corrige la instalación de mods envueltos en carpetas padre no estándar.
- **Bloqueo del Diálogo de Instalación**: Solucionado un TypeError silencioso de JavaScript al comprobar dependencias que dejaba bloqueado el botón de instalación y el texto de estado.
- **Tiempo de Espera en Peticiones de Red**: Añadido un límite de tiempo de 10 segundos a las solicitudes de la API de Nexus para evitar bloqueos por conexiones colgadas.

---

## [1.1.0] - 2026-07-31

### Añadido
- **Instancia Única de la Aplicación**: Plugin de instancia única de Tauri para evitar abrir múltiples ventanas. Abrir una nueva instancia restaura y enfoca la ventana existente.
- **Detección Automática de Steam / Xbox GDK**: Detección automática de la plataforma de Palworld (Steam o Xbox WinGDK) y resolución adecuada de rutas.
- **Instalador Secuencial de Dependencias por Prioridad**: Descarga e instalación automática y ordenada de dependencias requeridas (UE4SS siempre se instala primero, seguido de PalSchema).
- **Auto-Instalación de Dependencias al Restaurar Copias**: Restaurar un respaldo ZIP con mods de UE4SS o PalSchema verifica si faltan componentes e invita a instalarlos antes de restaurar.
- **Copia de Seguridad y Restauración de Mods**: Botones de "Copia de Seguridad" y "Restaurar Copia". Las copias se exportan como archivos ZIP categorizados (`UE4SS/`, `PalSchema/`, `Paks/`, `LogicMods/`) con nombres estructurados con fecha.
- **Auto-Importación de Mods Preinstalados**: Detección y registro automático de mods preexistentes en el primer inicio o escaneo, añadiéndolos al perfil activo.

### Corregido
- **Alternancia de Mods para Opcionales y Addons**: Resuelto el problema al instalar un mod principal y archivos opcionales del mismo mod que impedía alternarlos por separado.
- **Extracción de Mods Híbridos Multirruta**: Soporte corregido para archivos comprimidos con carpetas destinadas a múltiples ubicaciones a la vez.
- **Ruta de Instalación de UE4SS en Xbox GDK**: Solucionado un fallo donde reinstalar UE4SS en versiones de Game Pass apuntaba erróneamente a rutas de Steam (`Pal/Binaries/Win64`) en lugar de las específicas de Xbox (`Pal/Binaries/WinGDK/ue4ss`).
- **Sincronización y Persistencia de Perfiles**: Los escaneos ahora escriben inmediatamente las configuraciones en el archivo `profile.json` del perfil activo en disco.
- **Actualización de Distintivos en Tiempo Real**: Corrección de mayúsculas y minúsculas para que los distintivos de `UE4SS` y `PalSchema` se iluminen en verde de inmediato tras completar su instalación.

---

### 💬 Comunidad y Soporte
¿Necesitas ayuda, quieres reportar un error o sugerir una nueva función? Únete a nuestra comunidad oficial de Discord:
* **Comunidad de Discord:** [Unirse al Servidor de Discord (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)

---

### 📦 Instrucciones de Instalación

Puedes elegir entre la versión portátil o el instalador completo:

*   **Versión Portátil:** Descarga `palmodmanager.exe`. Puedes colocarlo en cualquier carpeta y ejecutarlo directamente sin instalación previa.
*   **Versión con Instalador:** Descarga `PalModManager_1.1.1_x64-setup.exe` y sigue el asistente de instalación para instalar la aplicación en tu sistema.
