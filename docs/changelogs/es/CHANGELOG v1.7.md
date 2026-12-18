# Registro de Cambios (Changelog)

Todos los cambios notables realizados en este proyecto se documentarán en este archivo.

## [1.7.4] - 2026-12-17

### Added
- **Auto-Actualizador Nativo**: Actualizaciones multiplataforma desde GitHub Releases con progreso en vivo e indicador en la barra lateral.
- **Visor Integrado de Cambios**: Notas de versión con búsqueda, filtros y soporte completo en 6 idiomas desde la barra lateral y Acerca de.
- **Instalador Inteligente de Mundos (`SaveGame`)**: Detecta archivos `Level.sav`, crea ranuras aisladas de 32 caracteres y respalda mundos antes de sobrescribir.
- **Visor `.docx`, Buscador Fijo y Paneles Redimensionables en el Editor**: Vista previa Markdown segura de `.docx`, apertura externa, buscador fijo y divisores arrastrables.
- **Nuevo Portal Web y GitHub Pages**: Sitio SPA de alto contraste con URLs limpias, Theme Studio, especificaciones técnicas, sección legal y 6 idiomas.

### Changed
- **Cambio Diferencial de Perfiles (Zero-IO)**: Mantiene intactos en disco los mods compartidos al cambiar de perfil para transiciones instantáneas.
- **Lanzamiento Xbox Game Pass y Detección Multi-Unidad**: Cascada de inicio WinGDK de 5 niveles y detección ampliada de `.GamingRoot` / `ModifiableWindowsApps`.
- **Pulido del Editor y Dumps UE4SS**: Iconos de carpeta en mods, iconos de documento para `.txt`/`.docx` y detección automática de librerías Steam.
- **Blindaje Linux Wayland, Mesa EGL y DMA-BUF**: Excluye librerías gráficas conflictivas en AppImage y activa `WEBKIT_DISABLE_DMABUF_RENDERER=1` en Nvidia/Wayland.
- **Seguridad Reforzada**: Bloquea path traversal (`..`), oculta credenciales OAuth en logs y sanitiza vistas HTML.

### Fixed
- **Pérdida de Mods al Cambiar de Perfil (`switch_profile`)**: Evita borrar mods activos sin respaldo al pasar a un perfil vacío y resuelve IDs `.pmm.json`.
- **Ruteo Multi-Híbrido y PalSchema ("Palvolve")**: Preserva subcarpetas `dlls/` y `Scripts/` de UE4SS y detecta `PalSchema/mods/<carpeta>` dinámicamente.
- **FOMOD Multi-Paso `Recommended`, `SelectAtMostOne` e i18n**: Conserva opciones `Recommended` entre pasos, permite desmarcar `SelectAtMostOne` y traduce la UI del asistente.
- **Miniatura `nxm://` y Toast Falso al Cancelar**: Pasa la portada del mod al instalador `nxm://` y corrige el aviso falso de éxito al cancelar.
- **Detección Falsa de PAK Obsoletos y `source_zip`**: Conserva `source_zip` al actualizar o instalar desde biblioteca.
- **PAKs Complementarios en Mods Híbridos ("Pal Work Priority")**: Rutea `.pak` complementarios a `LogicMods/` cuando el manifiesto solo declara UE4SS.

---

## [1.7.3] - 2026-10-10

### Added
- **Suite de Diagnóstico Forense Crash Doctor**: Pestaña de diagnóstico integrada en el escáner con interceptación de cierres inesperados en tiempo real, parser binario de minivolcados (`.dmp`) en Rust puro, extracción de aserciones de Unreal Engine, tokenización de marcos del árbol de llamadas que falló, inspección de memoria de módulos cargados y clasificación de alto nivel del origen del incidente (`pak_mod`, `ue4ss`, `game_engine`, `out_of_memory`, `directx`, `overlay`).
- **Centro Centralizado de Atajos de Teclado**: Subsistema modular de atajos con fuente única de verdad (`src/features/shortcuts/`) con un panel interactivo de configuración en Ajustes, grabación de combinaciones de teclas, detección de conflictos, restablecimientos individuales y globales, e insignias dinámicas de atajos reflejadas en todos los menús contextuales de clic derecho.
- **Estudio de Temas y Personalización Dinámica**: Suite de personalización con paleta de 16 colores de tema y reflejo visual CSS en tiempo real, importación y exportación de archivos `.pmmtheme.json`, sincronización automática de temas con el editor de código Monaco (`pmm-dark`, `pmm-light`, `pmm-custom`) y ajustador visual interactivo de encuadre para las marcas de agua de la app, barra lateral y editor.
- **Autodetección de Rutas del Juego en Múltiples Unidades**: Escáner reactivo que detecta instalaciones de Palworld en todas las letras de unidad (Steam `libraryfolders.vdf` y Xbox Game Pass) con validación de rutas en tiempo real y botón de autodetección en 1 clic en Ajustes.
- **Recuperación Rápida de Instantáneas Limpias en Save Health Doctor**: Detección automática de instantáneas limpias previas a la instalación de mods con acción de restauración en 1 clic directamente en el inspector de riesgos.
- **Salto Directo por ID o URL de Nexus**: Instalación y descubrimiento directos al pegar IDs numéricos de mods de Nexus o enlaces de mods en la búsqueda de Descubrir o en el menú contextual de clic derecho de Mods.

### Changed
- **Modernización con Iconos Vectoriales**: Reemplazados todos los emojis unicode sin formato y símbolos temporales en vistas, barras de navegación, modales, barras de estado y menús contextuales por iconos vectoriales SVG limpios que heredan los colores tipográficos del tema.
- **Renovación del Asistente de Instalación FOMOD**: Asistente rediseñado con tokens de diseño del tema, selectores de opciones alineados en la parte superior, tarjetas de vista previa de variantes de 110×75px con visor interactivo en caja de luz y una línea de tiempo paso a paso en la barra lateral.
- **Preservación de Configuraciones de Usuario en Tiempo de Ejecución**: Las actualizaciones de mods ahora reconocen, capturan en instantáneas y conservan automáticamente los archivos de configuración generados por el usuario (`.ini`, `.cfg`, `.toml`, `.yaml`, `.lua` y carpetas de almacenamiento persistente) en lugar de purgarlos como archivos obsoletos.
- **Contraste y Superficies del Tema Claro**: Rediseño completo del estilo en modo claro con superficies de tarjeta elevadas, bordes de alto contraste, tipografía compatible con normas WCAG e inyección temprana del tema en la pantalla de bienvenida para evitar parpadeos al iniciar.

### Fixed
- **Falso Estado "CANCELADO" en la Cola de Descarga**: Resuelto el solapamiento de llamadas en los modales de instalación y en la sincronización de finalización de FOMOD que anteriormente marcaba descargas exitosas como canceladas.
- **Coexistencia de Múltiples Archivos de Nexus**: Corregidas colisiones al instalar múltiples descargas opcionales desde la misma página de mod de Nexus, garantizando que los archivos coexistan de forma independiente sin sobrescribir archivos hermanos.
- **Restauración de Instantáneas en Save Health Doctor**: La reversión de instantáneas ahora restaura de manera exhaustiva `Level.sav`, `LocalData.sav`, `LevelMeta.sav` y el directorio completo de personajes `Players/`, evitando la desincronización del inventario de los jugadores y de los gremios.
- **Seguridad en Estructuras Polimórficas de MapObject**: Protegidos los modelos de actores de nivel en Unreal Engine 5 contra parches de bytes inválidos, previniendo errores de mundos corruptos en estructuras de mods desinstalados.
- **Preservación de Estado en el Panel de Detalles**: Alternar el estado habilitado de un mod o de componentes individuales `.pak` en la pestaña Técnica conserva la pestaña activa y la posición de desplazamiento en lugar de reiniciarse a la pestaña Información.
- **Buscador en el Editor de Configuración**: Corregido el funcionamiento de `Ctrl+F` y de la función Buscar del menú contextual dentro del editor de scripts y configuraciones de Monaco.

---

## [1.7.2] - 2026-09-22

### Added
- **Asistente Interactivo de Instalación FOMOD**: Asistente modular paso a paso con vistas previas de imágenes, memoria de elecciones al estilo MO2 para actualizaciones y reinstalaciones (`🟢 PREVIAMENTE SELECCIONADO`), deducción retroactiva de opciones desde el disco, soporte para múltiples codificaciones (UTF-16LE/BE, UTF-8 BOM) y versionado por consenso de tres fuentes.
- **Compartición de Perfiles Segura y Conforme a Términos (`.pmmprofile`)**: Exportación ligera de perfiles que comparte únicamente metadatos de mods, orden de carga y diferencias en configuraciones de usuario sin redistribuir archivos binarios de terceros. Incluye un solucionador de mods faltantes con enlaces de descarga directa y un asistente flotante de aplicación automática.
- **Puente con Steam Workshop ("Mods Artificiales de Workshop")**: Registra mods locales y de Nexus directamente en el menú nativo de Steam Workshop dentro de Palworld (`Mods/PalModSettings.ini`).
- **Integración Directa con Nexus Mods**: Apoya (Endorse), sigue y gestiona mods directamente desde la aplicación con caché local instantánea y nuevas pestañas de filtrado para mods seguidos y apoyados en la biblioteca.
- **Doctor de Salud de Partidas y Escáner Profundo GVAS**: Validación estructural de partidas guardadas contra catálogos compilados del motor para detectar parámetros dañados, bases huérfanas y referencias a recursos inexistentes, con reparación atómica de mundos y restauración de copias de seguridad en 1 clic.
- **Visor de Registros de UE4SS en Tiempo Real**: Visor de registros con transmisión en vivo y filtrado por nivel de severidad (`info`, `warning`, `error`, `crash`, `mod`), búsqueda integrada, numeración de líneas y salto directo al editor de código.
- **Escalado Dinámico Nativo de la Interfaz (100% Cero-Zoom)**: Escalado proporcional y fluido (`--ui-scale`) en todas las vistas, cuadros de diálogo y editor Monaco con control deslizante en Ajustes (85%–140%) y atajos de teclado universales (`Ctrl +`, `Ctrl -`, `Ctrl 0`).
- **Puente entre Escáner de Conflictos y Editor Monaco**: Los diagnósticos de escaneo se muestran directamente en el panel de Problemas de Monaco, y las correcciones en el editor resuelven automáticamente las advertencias del escáner en tiempo real con respaldos inmutables sin rotación (`.bak`).
- **Proceso de Trabajo Headless en Segundo Plano (`--pmm-worker`)**: Proceso de trabajo dedicado para tareas pesadas como análisis profundo de partidas y sanitización, manteniendo la interfaz 100% fluida.
- **Acción de Reinstalar Mod en Menú Contextual**: Reinstalación en 1 clic desde la biblioteca local para reiniciar fácilmente los asistentes FOMOD o restaurar mods a su estado original.

### Changed
- **Canal de Actualización con Limpieza Profunda (Clean-Slate)**: Crea instantáneas automáticas de las configuraciones de usuario y purga archivos obsoletos o renombrados del disco al actualizar mods basados en directorios (UE4SS y PalSchema), evitando conflictos por esquemas duplicados.
- **Resolución Dinámica de Recursos sin Recompilación**: Los catálogos del motor y mapeos ahora se resuelven dinámicamente desde manifiestos y descubrimiento en disco sin requerir identificadores de compilación fijos en el código.
- **Optimización de AppImage para Linux**: AppImages de Linux recompiladas con compresión Zstandard (zstd) y eliminación de librerías multimedia redundantes para un paquete notablemente más ligero.
- **Barras de Desplazamiento Mejoradas**: Barras de desplazamiento verticales ensanchadas con deslizadores semitransparentes de alto contraste en temas oscuros y claros.
- **Registro Detallado al Iniciar Mods Activos**: Al iniciar Palworld se registra en `palmodmanager.log` y en la consola una lista exhaustiva y numerada de los mods activos, versiones y tipos.

### Fixed
- **Conflictos entre Mods con Mismo ID de Nexus**: Corregida la detección de falsos conflictos que impedía la instalación secuencial y reactivación de mods con múltiples archivos que comparten el mismo ID de página de Nexus (por ejemplo, variantes de cuerpo de Renamon) mediante verificación de identidad física en disco.
- **Archivos de Configuración Huérfanos al Actualizar**: Las configuraciones fantasma anteriores se eliminan limpiamente del disco y de las instantáneas cuando una nueva versión deja de incluir archivos de configuración empaquetados (por ejemplo, SmartPause 1.3.14).
- **Archivos Internos de PalSchema Mal Clasificados como Configuraciones**: Excluidos los archivos internos `.json` y `.jsonc` de blueprints y tablas dentro de las carpetas de PalSchema (`blueprints`, `tables`, `schemas`, `templates`) del archivado de configuraciones y de las alertas de diferencias.
- **Estabilidad en Linux y SteamOS Multiplataforma**: Reemplazados los patrones de búsqueda con barra invertida de Windows por rutas universales, eliminando caídas al inicio en Linux (Issue #12), corregido el lanzamiento de juegos en entornos no-Windows mediante la URI oficial `steam://run/1623730`, y desacoplado `LD_LIBRARY_PATH` en AppImage.
- **Directorio Anidado `Content\` en Xbox Game Pass**: La detección de la raíz canónica del juego ahora gestiona automáticamente las estructuras de carpetas de Microsoft Store (`Palworld\Content\Pal\...`).
- **Reversión en Biblioteca de Mods y Retención de Metadatos**: Se impidió que la última versión de la API de Nexus sobrescribiera las versiones de reversión seleccionadas por el usuario, y se evitó que cadenas vacías borraran miniaturas, autores y descripciones.
- **Sincronización de Perfiles con PalSchema**: Corregido el falso estado de no instalado `PalSchema ✕` al cambiar de perfil gracias a la sincronización orientada al depósito de perfiles y comprobaciones en vivo en tiempo de ejecución.
- **Truncado de Errores en el Visor de Registros de UE4SS**: Los archivos de registro grandes (>2000 líneas) ya no descartan errores tempranos de inicio ni entradas de caídas durante el truncado.
- **Falsos "Cambios no Guardados" en el Editor Monaco**: Búferes de archivos identificados con claves compuestas `modId::filePath` y purga de búferes al desinstalar un mod, eliminando alertas erróneas de cambios sin guardar.
- **Posicionamiento del Panel Flotante de Descargas**: Reubicado el panel flotante de descargas NXM en la esquina inferior izquierda, manteniendo completamente accesibles los botones Guardar y Revertir en el editor Monaco.
- **Seguridad contra Ataques CSRF en OAuth**: Reforzada la recepción de autenticación de Nexus OAuth con verificación estricta y obligatoria del parámetro de estado anti-CSRF (`state`).
- **Detección Segura de Hooks**: Mejorado el escáner de hooks para reconocer funciones envolventes defensivas en Lua (`safeRegisterHook`, `safeNotifyOnNewObject`) sin producir falsos positivos.

---

## [1.7.1] - 2026-09-09

### Added
- **Pak Tweaker y Editor Binario de Recursos en el Sitio**: Inspecciona y modifica directamente propiedades cocinadas de Unreal Engine y celdas de DataTables dentro de archivos mod `.pak` sin necesidad de herramientas externas.
  - **Copias de Seguridad de Seguridad Intactas**: Genera automáticamente una copia `.original.bak` antes de la primera modificación, garantizando reversión en 1 clic en cualquier momento.
  - **Visor Interactivo de Cuadrícula DataTable**: Pestaña dedicada que muestra estadísticas de objetos, tasas de botín y parámetros de pals en una tabla con búsqueda integrada y edición de celdas (`✏️`).
  - **Comparador en Vivo de Diferencias de Blueprints CDO**: Tabla de 5 columnas con Nombre de Propiedad, Tipo, Valor Original del Juego, Valor del Mod y restauración en 1 clic al valor original.
  - **Barra de Filtrado de Ruido en 3 Modos**: Alterna al instante entre `[ 🎯 Ajustes Editables ]`, `[ ⚡ Todas las Diferencias Brutas ]` y `[ 📋 Todas las Propiedades ]`.
- **Panel de Recursos de Desarrollo del Motor**: Pestaña independiente de Ajustes `🛠️ Recursos de Desarrollo` con indicador del Manifiesto Maestro que muestra el Build ID de Steam, versión del juego y recuento de recursos. Ofrece un panel unificado con 9 recursos para Mapeos de Unreal (`.usmap`), cabeceras C++ del SDK (`Pal.hpp`), mapeos de propiedades (`.jmap`) y herramientas automáticas de volcado.
- **Aislamiento de Biblioteca de Mods por Perfil**: La Biblioteca Local ahora respeta estrictamente el perfil activo. Los mods instalados en otros perfiles se muestran como "No Instalados" con un botón activo de "Instalar en Perfil".
- **Mejoras en la Integración con Steam Workshop**:
  - Las tarjetas de la biblioteca de Workshop muestran números de versión reales extraídos de `Info.json` en lugar de "desconocido", eliminando avisos de actualización erróneos.
  - Las tarjetas de Workshop muestran el estado de instalación por perfil con botones dedicados para "Instalar en Perfil" y "Eliminar del Perfil" (🗑️).
  - La eliminación segura protege los directorios de Steam Workshop: desvincular un mod de workshop lo retira del perfil activo sin eliminar los archivos descargados por Steam.
  - La compatibilidad con Steam Workshop queda restringida a instalaciones de Steam (deshabilitada limpiamente en Xbox / Game Pass).
- **Editor de Código Monaco con Autocompletado Inteligente**: Editor integrado con autocompletado de reflexión C++ de Palworld, sugerencias en vivo de Blueprints del juego (>20.000 clases extraídas directamente de los paks del juego), autocompletado de DataTables y filas de PalSchema (423 tablas, 149.000 filas), panel de diagnósticos en vivo, correcciones rápidas en 1 clic y creación de archivos/carpetas desde el editor.
- **Notas Personalizadas de Mods**: Escribe y guarda notas personales, recordatorios de orden de carga y atajos de teclado personalizados en cualquier tarjeta de mod mediante el panel de detalles y el menú contextual.
- **Modo Dual de Activación para UE4SS**: Elige entre aislamiento estándar por carpetas (`enabled.txt`) y control directo mediante `mods.txt`, con formato limpio por categorías.
- **Explorador de Reflexión USMAP**: Navega e inspecciona estructuras, clases, enumeraciones y propiedades del motor de Palworld directamente en el Inspector de Base de Datos (`🗄 DB`).
- **Gestor de SDK en C++**: Gestiona e indexa cabeceras del SDK de Palworld en Ajustes con sincronización en la nube en 1 clic e importación de carpetas locales.
- **Herramientas de Mitigación de Conflictos y Atajos**: Acciones en 1 clic para deshabilitar o editar en las tarjetas de conflicto y detección inteligente de colisiones de atajos con recomendaciones automáticas de reasignación.
- **Mejoras en el Empaquetador de Mods**: Vista de lista de archivos en árbol jerárquico, perfil predefinido para carpetas de Vortex y empaquetado dual en 1 clic para Steam y Xbox.
- **Localización Completa en 6 Idiomas**: Cobertura total de traducción en todas las herramientas nuevas, editor y menús (Español, Inglés, Portugués, Chino Simplificado, Japonés, Coreano).

### Changed
- **Área de Trabajo y Rendimiento del Editor**: Espacio de trabajo a pantalla completa con atajos de teclado nativos (`Ctrl + S`, `Shift + Alt + F`) y cambio de mod sin latencia.
- **Rendimiento de Base de Datos y USMAP**: Búsquedas significativamente más rápidas, menor consumo de memoria y listas con desplazamiento fluido.
- **Gestión No Destructiva de `mods.txt`**: Conserva comentarios personalizados, encabezados y órdenes manuales de carga durante la sincronización de perfiles.
- **Optimización y Arquitectura del Código**: Modularizados los subsistemas centrales para mantener los archivos fuente ligeros, verificables y dentro de límites estrictos de líneas de código.

### Fixed
- **Navegación Precisa por Líneas**: Al pulsar "Editar" o "Previsualizar" en los diagnósticos se salta exactamente a la línea del script con un breve resaltado visual.
- **Modal de Detalles de Nexus**: Corregida la falta de respuesta al pulsar "Actualizar Mod" en mods instalados.
- **Reflexión del Motor y Diagnóstico de Hooks**: Mejorado el análisis de métodos C++ y eliminadas advertencias de falsos positivos en recursos de Blueprints.
- **Estabilidad de Steam Workshop y Perfiles**: Corregidos conteos en 0, sincronización de activación en `PalModSettings.ini`, detección de PalSchema en Workshop y preservación del estado entre perfiles.
- **Manejadores de Archivos y Enrutamiento**: Solucionados fallos de instalación con archivos `.7z`/`.rar` y corregidas rutas erróneas en mods Híbridos y de Altermatic.
- **Reescaneo con Auto-Adición de Workshop**: Se evitó que los escáneres en segundo plano volvieran a añadir automáticamente mods de Workshop desvinculados a los perfiles activos.
- **Interfaz y Traducciones**: Corregidas etiquetas de selección múltiple, desduplicados botones de carpetas y añadidas claves de traducción faltantes.

---

## [1.7.0] - 2026-08-31

### Added
- **Soporte Completo para Altermatic y UniPalUI**: Compatibilidad nativa para mods de reemplazo dinámico en Altermatic y UniPalUI, enrutando archivos `.pak` a `~mods/` y configuraciones a `SwapJSON/`, gestionando el ciclo completo de habilitar/deshabilitar por perfil y manteniendo `_LoadList.json` sincronizado automáticamente.
- **Bóveda de Copias de Seguridad de Mundos PMM**: Gestiona y restaura copias de seguridad de mundos con restauración segura en 1 clic.
- **Paquetes de Perfiles Cooperativos**: Exporta e importa configuraciones completas de mods con sus dependencias y configuraciones en un único archivo `.zip` / `.pmmprofile`.
- **Fusión de Configuraciones y Comparador de Respaldos**: Comparación visual de archivos lado a lado con fusión inteligente que preserva las opciones personalizadas durante las actualizaciones.
- **Bóveda de Versiones de Dependencias**: Archiva y revierte versiones de UE4SS y PalSchema en 1 clic manteniendo intactas las configuraciones de los mods.
- **Motor PMM-Core**: Framework reactivo ultraveloz con tipado estricto en el DOM y tiempos de respuesta instantáneos.
- **Velocidad de Descarga y Tiempo Estimado**: Velocidad de descarga en tiempo real (`⚡ MB/s`) y tiempo restante en la cola de Nexus.
- **Doctor de Salud de Partidas**: Detecta y limpia clases de mods huérfanas para corregir caídas al cargar, con inspector de ajustes del mundo.
- **Inspector Profundo de Paks y UAssets**: Inspección en Rust puro de archivos `.pak`, `.uasset` / `.uexp` y recursos binarios.
- **Inspector de Texturas en GPU**: Previsualiza texturas e imágenes de mods directamente en la app con filtros de canales y exportación en PNG.
- **Reversión de Mods en la Biblioteca**: Conserva versiones descargadas anteriores para revertir actualizaciones en cualquier momento con 1 clic.
- **Insignias de Creador de Nexus**: Añadidas insignias de autor de mod y contadores de descargas totales acumuladas.
- **Editor de Código Mejorado**: Sangría automática, contador de línea y columna, y resaltado de sintaxis para diversos formatos.
- **Mapeos de Esquemas de Unreal Engine (.usmap)**: Parser de USMAP v4 en Rust puro y motor de sincronización con GitHub para inspección profunda de recursos cocinados y decodificación de DataTables con detección de compilación de Steam ACF sin conexión.
- **Constructor Manual de Parches de Compatibilidad (Beta)**: Resuelve colisiones de recursos `.pak` superpuestos seleccionando los recursos ganadores y compilando parches de prioridad unificados (`zzz_PMM_Patch_*_P.pak`) mediante `repak` y `retoc` nativos.
- **Escáner de Colisiones y Conflictos**: Detección multicapa de colisiones entre recursos Pak, tablas de PalSchema y hooks de Lua.
- **Compatibilidad con Xbox Game Pass (IoStore)**: Detección y conversión integrada de IoStore (`.utoc`/`.ucas`).
- **Comportamiento Inicial de Carpetas Virtuales**: Comportamiento configurable al inicio (Expandidas, Contraídas, Recordar último estado).

### Changed
- **Cambio de Perfil Asíncrono sin Congelamientos**: Cambio instantáneo de perfiles impulsado por enlaces duros NTFS sin copias redundantes y ejecución asíncrona sin bloqueos en la interfaz.
- **Inicio Más Veloz**: Inicialización optimizada y eliminación de retrasos por reescaneo en segundo plano.
- **Base de Código Modular**: Desacoplados archivos monolíticos en módulos limpios organizados por dominio.
- **Ajustes Instantáneos**: Los cambios en opciones de la interfaz se aplican de inmediato sin requerir recargar.
- **Interfaz Optimizada**: Diseños más compactos para las tarjetas del instalador y las listas de mundos.
- **Registro Estructurado**: Estandarizados los registros en doble capa (frontend y backend).

### Fixed
- **Tormentas de Eventos del Observador de Archivos**: Pausados los observadores del sistema de archivos durante los cambios de perfil para evitar reescaneos duplicados.
- **Comprobación de Actualizaciones de UE4SS**: Corregida la detección de marcas de tiempo en versiones de GitHub con binarios actualizados.
- **Superposición de Modales**: Corregidas alertas emergentes que aparecían por detrás de los modales abiertos.
- **Higiene de la Base de Datos**: Evitadas escrituras redundantes en disco cuando los metadatos no sufren cambios.
- **Claves de Traducción**: Auditadas y corregidas claves de traducción faltantes y duplicadas.

---

### 💬 Comunidad y Soporte
¿Necesitas ayuda, quieres informar de un error o sugerir una nueva función? Únete a nuestra comunidad oficial en Discord:
* **Comunidad de Discord:** [Unirse al servidor de Discord (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)
* **Apoyar el Proyecto:** [Cómprame un café en Ko-fi](https://ko-fi.com/olivo28) *(o contacta por Discord para Binance Pay QR)*

---

### 📦 Instrucciones de Instalación

Puedes elegir entre la versión portable o el instalador completo:

*   **Versión Portable:** Descarga `palmodmanager.exe`. Puedes colocarlo en cualquier carpeta y ejecutarlo directamente sin instalación.
*   **Versión con Instalador:** Descarga `PalModManager_1.7.4_x64-setup.exe` y sigue el asistente de instalación para instalar la aplicación en tu sistema.
