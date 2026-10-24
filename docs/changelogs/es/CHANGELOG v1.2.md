# Registro de Cambios

Todos los cambios notables de este proyecto se documentarán en este archivo.

## [1.2.2] - Hotfixes

### Añadido
- **Carpetas de Acceso Rápido**: Añadidos botones en el panel de Ajustes para abrir rápidamente en el explorador de archivos las carpetas `~mods`, `LogicMods` y `UE4SS/Mods` de Palworld, así como el almacenamiento base de la aplicación y la carpeta del perfil activo.

### Corregido
- **Selección de Destino de Pak**: Corregido un fallo de la interfaz donde el destino Pak seleccionado (ej. `LogicMods` frente a `~mods`) se ignoraba en mods `Híbridos` debido a la destrucción prematura del elemento DOM antes de leer su valor.
- **Persistencia del Distintivo de Actualización**: Resuelto un error donde actualizar un mod no escribía correctamente el archivo de caché `.nexus.json` y los metadatos `.pmm.json` en disco, provocando que el aviso de actualización persistiera tras escaneos o cambios de perfil.

### Eliminado
- **Claves de API de NexusMods**: Eliminado por completo el uso y soporte de claves de API de NexusMods.

---

## [1.2.1] - Hotfixes

### Añadido
- **Selector de Destino de Pak para Mods Híbridos**: Añadido selector en el diálogo de previsualización para elegir dónde se instalan los archivos `.pak` de mods híbridos (`~mods` o `LogicMods`).
- **Limpieza de Perfil (Vaciar Perfil)**: Añadido el botón "Vaciar" al gestor de perfiles para eliminar todos los archivos, configuraciones y listas de mods de un perfil sin borrar el contenedor del perfil.
- **Vista de Lista Detallada Estilo Explorador**: Vista compacta alternativa con columnas para Nombre, Estado, Tipo, Versión, Ruta, Archivos Extra y Fecha, con ordenación por encabezados.
- **Redirección y Migración de Almacenamiento**: Soporte en Ajustes para elegir dónde se guardan la base de datos, perfiles y biblioteca (AppData por defecto, carpeta portátil o directorio personalizado) con migración automática.
- **Renombrado y Auto-Migración de BD**: La base de datos ahora se llama `pmm_database.db`, migrando y renombrando automáticamente archivos heredados `mod-manager.db`.

### Modificado
- **Rediseño del Modal de Perfiles**: Ajustada la interfaz de perfiles aumentando el ancho a 480px para distribuir las acciones con mayor holgura.

### Corregido
- **Falsos Positivos de Dependencias**: Corregido el aviso erróneo de "Falta PalSchema" al instalar mods estándar con archivos JSON de metadatos (como `modinfo.json`).
- **Precisión en la Detección de PalSchema**: Detección acotada a carpetas de configuración estándar (`pals/`, `spawns/`, `items/`), evitando asignaciones incorrectas de tipo.
- **Depuración de Búsqueda**: Eliminada la aparición de carpetas virtuales vacías al filtrar con el buscador.
- **Prevención de Tarjetas Duplicadas**: Resuelto el problema de duplicación de tarjetas al actualizar mods híbridos o paquetes con sufijos de versión en el nombre de archivo.
- **Filtrado de Carpetas de Plataforma**: El instalador ahora descarta automáticamente carpetas envoltorio (`(STEAM)`, `(XBOX)`, `Win64`, `WinGDK`) según la edición del juego en uso.
- **Soporte para Mods DLL en C++**: Detección mejorada para reconocer mods de UE4SS compuestos únicamente por archivos `.dll` sin scripts `.lua`.
- **Alternancia de Mods Nativos de UE4SS**: Resuelto un error que impedía actualizar `mods.txt` al habilitar o deshabilitar mods nativos debido a rutas relativas desalineadas.

---

## [1.2.0]

### Añadido
- **Compatibilidad con Archivos .7z**: Soporte nativo para instalar mods en formato `.7z`, tanto mediante arrastrar y soltar como desde el diálogo de selección de archivos.
- **Compatibilidad con Linux**: Soporte de compilación y ejecución nativa en Linux, aislando llamadas Win32 y estableciendo directorios estándar (`~/.local/share/PalModManager`).
- **Canalón con Números de Línea en el Editor**: Añadida numeración de líneas a la izquierda del editor de configuración, sincronizada con el desplazamiento vertical.
- **Navegación de Mods Híbridos en el Editor**: Soporte para examinar y editar archivos de las carpetas de UE4SS y PalSchema simultáneamente bajo raíces separadas.
- **Clonación de Perfiles**: Botón "Clonar" en el gestor de perfiles para duplicar perfiles completos con sus configuraciones y archivos físicos respaldados.
- **Carpetas Virtuales de Mods (Estilo Explorador)**: Carpetas virtuales interactivas en la cuadrícula para organizar mods, con navegación por migas de pan y menú contextual para entrar, renombrar, borrar, alternar o buscar actualizaciones.

### Modificado
- **Interacción con Tarjetas**: Comportamiento adaptado al Explorador de archivos:
  - **Un Clic**: Selecciona o deselecciona tarjetas (compatible con selección múltiple y arrastrar).
  - **Doble Clic**: Abre el panel de detalles del mod o navega dentro de la carpeta virtual.

### Corregido
- **Estabilidad del Editor en Mods Híbridos**: Solucionado un fallo al abrir mods híbridos con archivos binarios `.pak` en sus carpetas, omitiendo de forma segura el análisis de archivos no legibles.
- **Mejoras de Experiencia en el Editor**: Barra de búsqueda flotante que no obstruye el código, corrección de cursor al buscar, corrección del resaltado de sintaxis y visualización de archivos `.md` en modo edición por defecto.
- **Simplificación de Detección del Juego**: Reemplazo de llamadas inseguras por una comprobación limpia y multiplataforma que reporta con exactitud la instalación de Palworld.
- **Flujo de Actualización de Mods**: Corrección de la estructura de paquetes durante actualizaciones, eliminando archivos obsoletos y preservando el estado activo o desactivado.
- **Unificación de Nombres de Mods**: Sugerencias de nombres coherentes basadas en el nombre del archivo ZIP con respaldo en metadatos de Nexus.
- **Soporte para Archivos JSONC**: Soporte completo para comentarios en archivos `.jsonc` en el editor sin errores de análisis al guardar.

---

### 💬 Comunidad y Soporte
¿Necesitas ayuda, quieres reportar un error o sugerir una nueva función? Únete a nuestra comunidad oficial de Discord:
* **Comunidad de Discord:** [Unirse al Servidor de Discord (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)

---

### 📦 Instrucciones de Instalación

Puedes elegir entre la versión portátil o el instalador completo:

*   **Versión Portátil:** Descarga `palmodmanager.exe`. Puedes colocarlo en cualquier carpeta y ejecutarlo directamente sin instalación previa.
*   **Versión con Instalador:** Descarga `PalModManager_1.2.2_x64-setup.exe` y sigue el asistente de instalación para instalar la aplicación en tu sistema.
