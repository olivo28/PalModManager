# Registro de Cambios

Todos los cambios notables de este proyecto se documentarán en este archivo.

## [1.4.2] - 2026-08-10

### Corregido
- **Adherencia de Mods en Perfiles**: Corregido un problema donde los mods persistían y se copiaban solos a perfiles vacíos recién creados al cambiar de perfil. Se eliminó la herencia automática de mods escaneados para que los cambios de perfil dependan estrictamente de su configuración.
- **Colisión de IDs de Nexus y Addons**: Restauradas las comprobaciones de coincidencia de nombres de carpeta e identidad física al vincular IDs de Nexus. El gestor ahora reconoce paquetes complementarios, interfaces y addons (ej. *PalPriority* y *PalPriority UI*) que comparten la misma página de Nexus como mods separados en lugar de sobrescribirse.
- **Actualizaciones Erradas de Mods**: Resuelto el problema por el cual actualizar un mod sobrescribía accidentalmente a otro debido a la colisión de IDs de Nexus mencionada anteriormente.
- **Duplicación de Carpetas Anidadas al Instalar**: Se cambió la dirección de búsqueda heurística de directorios de `position()` (izquierda a derecha) a `rposition()` (derecha a izquierda). Esto garantiza que los mods empaquetados con carpetas anidadas del mismo nombre (como *Progressive Capture Mastery*) instalen rutas relativas limpias directamente en vez de duplicar carpetas intermedias.
- **Detección Prioritaria de Carpetas en Mods Híbridos**: Reestructuradas las heurísticas de detección para evaluar primero los límites de código (scripts LUA/DLLs). Esto asegura que los mods híbridos (ej. *PalWellbeing*) prioricen correctamente el nombre de su carpeta de UE4SS sobre las de PalSchema (vital para el orden de carga en `mods.txt`).
- **Detección de Actualizaciones en Instalador por Lotes**: Corregido un problema donde actualizar mods desde el instalador en lote recurría silenciosamente a una instalación limpia en lugar de sobrescribir el mod existente.
- **Instalación Limpia de PalSchema con FLO**: Corregido un fallo crítico donde instalar un mod PalSchema por primera vez con Force Load Order activo saltaba por completo la reubicación a Storage y la creación de uniones NTFS. El flujo de instalación ahora refleja fielmente el de activación.
- **Interruptores Individuales para Preservar Ajustes**: Añadidos interruptores por clave en el modal de vista previa de Config Merge para conservar o descartar selectivamente ajustes individuales durante las actualizaciones de mods.

---

## [1.4.1] - 2026-08-09

### Añadido
- **Navegación Directa al Código en el Editor**: Añadido el botón de acción `Código` junto a los atajos de teclado en la vista de escaneo. Al pulsarlo, abre de inmediato el Editor de Configuración integrado, cambia al mod y script correspondiente y se desplaza directamente a la línea de registro.
- **Segregación de Auto-Conflictos (Duplicados Internos)**: Modificado el escáner de conflictos para distinguir entre colisiones entre diferentes mods y duplicados internos dentro de un mismo mod, agrupando estos últimos en un panel desplegable dedicado.
- **Ajustes Aislados y Configuración por Perfil**: Aislamiento a nivel de perfil para `force_load_order_ue4ss`, `force_load_order_palschema` y `hide_native_mods`, con resolución secundaria a los ajustes globales.
- **Instantáneas y Restauración de mods.txt**: Respaldo y restauración automática del estado de `mods.txt` al alternar entre perfiles.
- **Interfaz Mejorada del Gestor de Perfiles y Distintivos FLO**: Integración directa de indicadores Force Load Order (FLO) en los distintivos de `UE4SS` y `PalSchema`, mayor tamaño de ventana modal y notificaciones reactivas de cambio.
- **Fusión Inteligente de Configuración (Config Merge)**: Preserva ajustes personalizados dentro de archivos de configuración (`.json`, `.jsonc`, `.ini`, `.cfg`, `.txt`) durante las actualizaciones, combinando valores modificados por el usuario con las opciones entrantes.
- **Modal de Vista Previa de Fusión de Ajustes**: Previsualización interactiva de diferencias en el diálogo de instalación/actualización que detalla cambios en configuraciones: valores conservados (con comparativa antes/después), nuevas opciones y ajustes obsoletos.

### Corregido
- **Exclusión de Variables Dinámicas en Conflictos de Teclas**: Evita falsos positivos de conflicto en atajos con configuraciones dinámicas que hacen referencia a variables en vez de teclas estáticas.
- **Parser Robusto de JSONC/JSON**: Eliminación automática de marcas de orden de bytes (BOM) UTF-8 e ignorado de archivos vacíos para prevenir advertencias genéricas de análisis.
- **Recorrido de Archivos ZIP y Filtrado de Hojas**: Exclusión de archivos sueltos no relevantes (como `install.bat`) de las heurísticas de selección de raíz y corrección del recorrido en archivos anidados.
- **Prevención de Pánicos en el Instalador**: Solucionado un pánico de hilo en Tokio dentro del extractor ZIP al procesar rutas vacías o entradas sin nombres válidos.
- **Heurísticas Inteligentes para Nombres y IDs de Nexus**: Algoritmos de limpieza de derecha a izquierda para detectar IDs de Nexus al final del archivo ignorando prefijos numéricos introducidos por usuarios (ej. `1 - ModName`).
- **Limpieza del Registro de Mods Complementarios**: Subcarpetas complementarias de UE4SS se eliminan debidamente de `mods.txt` cuando el mod primario se desactiva o desinstala.
- **Limpieza de Directorios de Origen tras Migración**: Eliminación automática de directorios antiguos de `profiles` y `mods-library` tras una migración exitosa.
- **Límite de Búsqueda Optimizado en el Editor**: Tope de 300 resultados en búsquedas de configuración para evitar bloqueos de interfaz con términos genéricos.
- **Prevención de Arrastre Accidental en el Mod Packer**: Restricción del arrastre en el árbol únicamente al clic izquierdo, evitando arrastres accidentales con clic derecho.

---

## [1.4.0] - 2026-08-08

### Añadido
- **Gestor Exclusivo de Orden de Carga de PalSchema (Exclusivo en Windows)**: Control total sobre la secuencia de carga de mods de PalSchema mediante redirección de carpetas con **Uniones NTFS** sin requerir permisos de administrador (UAC). Los directorios físicos se mantienen aislados en `/Storage` (evitando doble carga) mientras se generan enlaces ordenados numerados (`001_`, `002_`, etc.) en `/mods`.
- **Gestor Dinámico de Orden de Carga de UE4SS**: Nueva pestaña **Carga** en la barra lateral para gestionar interactivamente la secuencia de carga de mods con soporte para arrastrar y soltar.
- **Paneles Duales de Carga Paralelos**: Visualización en dos columnas independientes con barras de desplazamiento dedicadas para organizar mods de UE4SS y PalSchema simultáneamente.
- **Instalador Rediseñado Basado en Metadatos**: Sustitución del instalador heredado por un analizador centrado en metadatos (`modinfo.pmm.json` / `.pmm.json`), extrayendo con precisión versión, autor, descripción, ID de Nexus y rutas complejas de mods híbridos.
- **Árbol Interactivo de Previsualización**: Visualizador de árbol desplegable en instaladores individuales y por lotes para inspeccionar el contenido de los archivos ZIP antes de instalarlos.
- **Sincronización de Transición de Estados**: Gestión automática del orden de carga, alternando dinámicamente configuraciones entre `enabled.txt` y `mods.txt`.

### Corregido
- **Barras de Desplazamiento en Vistas de Escaneo**: Desplazamiento habilitado en los paneles de escaneo de conflictos y gestor de atajos de teclado.
- **Heurísticas de Carpetas y Plataformas**: Protección de nombres reales frente a envoltorios de plataformas (`(STEAM)`, `(XBOX)`).
- **Manifiesto Inteligente de Empaquetado**: Mod Packer ahora soporta guardar IDs de Nexus y genera `modinfo.pmm.json` dentro del archivo ZIP.
- **Limpieza Exhaustiva al Eliminar Mods**: Eliminación de todas las instancias del nombre de carpeta en `mods.txt`.

---

### 💬 Comunidad y Soporte
¿Necesitas ayuda, quieres reportar un error o sugerir una nueva función? Únete a nuestra comunidad oficial de Discord:
* **Comunidad de Discord:** [Unirse al Servidor de Discord (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)

---

### 📦 Instrucciones de Instalación

Puedes elegir entre la versión portátil o el instalador completo:

*   **Versión Portátil:** Descarga `palmodmanager.exe`. Puedes colocarlo en cualquier carpeta y ejecutarlo directamente sin instalación previa.
*   **Versión con Instalador:** Descarga `PalModManager_1.4.2_x64-setup.exe` y sigue el asistente de instalación para instalar la aplicación en tu sistema.
