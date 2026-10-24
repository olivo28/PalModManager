# Registro de Cambios (Changelog)

Todos los cambios notables realizados en este proyecto se documentarán en este archivo.

## [1.6.2] - 2026-08-25

### Added
- **Respaldo Universal de Imágenes vía DNS-over-HTTPS (DoH)**: Integrado un proxy DoH multietapa resiliente (`DNS del Sistema → Cloudflare 1.1.1.1 → Google 8.8.8.8`) en todas las vistas de la app (Descubrir, Mods Instalados, Biblioteca, Panel de Detalles, Instalador y Perfil de Nexus) para omitir de forma transparente bloqueos de ISP/cortafuegos en los servidores de entrega de imágenes de Nexus (`staticdelivery.nexusmods.com`), acompañado de almacenamiento en caché WebP en disco.
- **Pestaña de Ajustes de Red y Fuentes**: Añadida una pestaña dedicada de Red y Fuentes con selector de resolución DNS (Auto, Sistema, Cloudflare, Google), inspección del tamaño de la caché en tiempo real con purga en 1 clic y enlaces transparentes verificados a los repositorios oficiales de dependencias (UE4SS y PalSchema de Okaetsu).
- **Filtro de Estado de Instalación y Ordenación Multicriterio en la Biblioteca**: Añadido filtrado por estado de instalación (Todos los Mods, Solo Instalados, No Instalados, Actualizaciones Disponibles) y ordenación flexible (Nombre A-Z, Instalados Primero, No Instalados Primero, Fecha de Adición) en las vistas de biblioteca Local y de Workshop.
- **Descompresor Nativo de 7-Zip y Múltiples Códecs**: Incorporado `sevenz-rust` en Rust puro y soporte ampliado de códecs ZIP (LZMA, LZMA2, Bzip2, Zstd) para leer y extraer archivos `.7z` y `.zip` directamente sin depender de herramientas externas del sistema (`tar.exe`), eliminando errores de códec no compatible en Windows 10/11.
- **Identidad Visual Oficial de PalSchema**: Integrada la iconografía oficial `{ p }` diseñada y facilitada por Okaetsu.

### Fixed
- **Enlaces Externos en Ajustes**: Corregidos los botones "Ver Código Fuente ↗" en Ajustes que no respondían, enrutando correctamente las URLs a través del navegador nativo del sistema (`open_url`).
- **Control de la Tecla Escape en la Caja de Luz de Descubrir**: Añadido atajo de teclado (`Escape`) para cerrar de inmediato el visor de imágenes a pantalla completa y el modal de detalles.
- **Autosincronización de Nexus OAuth y Recuperación de Sesión Expirada 401**: Resuelto un problema en el que dejar PMM abierto durante largos periodos causaba errores 401/402 de no autorizado en la pestaña Descubrir, refrescando tokens bajo demanda y proporcionando respaldo anónimo para consultas públicas de mods.
- **Bucle de Recarga y Parpadeo de Imágenes**: Corregido un fallo en el que la ausencia de recursos estáticos empaquetados en versiones portables provocaba bucles rápidos de recarga recursiva `onerror`, causando parpadeos en las tarjetas de mods.
- **Prioridad de Detección de Mods de Datos de PalSchema**: Mejoradas las heurísticas de clasificación para mods de datos de PalSchema que contienen carpetas internas de definición.

---

## [1.6.1] - 2026-08-25

### Added
- **Gestión de Almacenamiento y Caché**: Añadido un inspector y limpiador de espacio en disco en Ajustes (en Seguridad y Respaldo) para consultar el espacio usado por Descargas Temporales (`PalModManager_Downloads`) y la Biblioteca Local (`mods-library`), con purga en 1 clic y acceso rápido a carpetas.
- **Insignia de Estado "Instalado" en Detalles del Mod**: Añadida una etiqueta activa `Instalado (vX.Y.Z)` en la vista de detalles de Descubrir al inspeccionar un mod que ya se encuentra instalado.
- **Localización Completa de Almacenamiento**: Cobertura de traducción completa en los 6 idiomas para los controles de gestión de almacenamiento y avisos emergentes.

### Changed
- **Gestión de Descargas Directas por Flujo HTTP CDN**: Ampliado el canal de descargas nativo para admitir enlaces directos CDN HTTP/HTTPS junto con el protocolo `nxm://` para descargas Premium en 1 clic.
- **Liberación de Bloqueo de Archivos en Descargas**: Añadida liberación inmediata del manejador de archivos al finalizar la descarga para evitar bloqueos del sistema operativo durante la extracción.
- **Dimensiones Optimizadas del Modal de Actualización**: Ampliada la ventana modal para albergar cómodamente las notas de versión y las herramientas de comparación sin saturación visual.

### Fixed
- **Bloqueo del Instalador en Fase de Análisis**: Corregido un error `ReferenceError` durante la comparación de versiones que hacía que el modal se quedara congelado en "Analizando estructura del mod...".
- **Cierre Inesperado por Doble Instancia**: Resuelta una inicialización duplicada del complemento de instancia única que cerraba la aplicación por error.
- **Deformación de la Tarjeta de Previsualización**: Corregido el encogimiento de la tarjeta izquierda en el modal de actualización, preservando sus proporciones de imagen.
- **Cierre Automático de Detalles al Descargar**: Garantizado que el panel de detalles de Descubrir se cierre limpiamente al iniciar una descarga y abrir el instalador.

---

## [1.6.0] - 2026-08-24

### Added
- **Pestaña de Descubrimiento de Nexus Mods**: Navegador de mods de Palworld integrado con búsqueda en vivo, filtros avanzados (Categorías, Asistido por IA, Calidad de Vida, Contenido para Adultos, Rango de Tiempo), ordenación (Tendencias, Más Apoyados, Más Descargados, Más Recientes) e instalación en 1 clic.
- **Modal Enriquecido de Detalles del Mod**: Vista de inspección completa con formato BBCode a HTML, pestañas de spoilers, vídeos incrustados, lista clasificada de archivos (Principal, Actualización, Opcionales y Archivados), sellos de verificación antivirus e historial de cambios.
- **Integración Completa con Nexus Mods OAuth 2.0 (SSO)**: Autenticación en 1 clic con visualización de avatar, cifrado seguro de credenciales AES-GCM y estadísticas de perfil persistentes.
- **Acciones Sociales y Detección de Autoría**: Apoyar (Endorse), seguir y consultar publicaciones/errores directamente desde la app, con detección de autoría (`👑 Autor`) para evitar auto-apoyos involuntarios.
- **Manejador Nativo de Protocolo NXM (`nxm://`)**: Descargas directas en 1 clic desde Nexus Mods con bandeja de cola de descarga en tiempo real, velocidad de transferencia e instalación automática multicomponente.
- **Ajustes de Asociación de Protocolos**: Conmutador en Ajustes para registrar y alternar el manejo del protocolo `nxm://` de Palworld en Windows.
- **Fusión Inteligente de Configuraciones Lua (`.lua`)**: Ampliado el motor de fusión inteligente para configuraciones `.lua`, preservando automáticamente asignaciones de teclas y ajustes personalizados durante las actualizaciones.
- **Localización Ampliada**: Cobertura total de traducción en los 6 idiomas para todos los filtros, estados de escaneo y cuadros de diálogo.

### Changed
- **Navegación Multicomponente de Mods**: Botones de acceso rápido y acciones en el menú contextual para abrir directamente subdirectorios de cada mod (UE4SS, PalSchema, Pak, LogicMods).
- **Extracción de Archivos y Sanitización Jerárquica**: Mejorada la detección de la raíz para evitar aplanar carpetas internas que comparten el mismo nombre que el mod.
- **Pestaña de Workshop Adaptable al Perfil**: Visibilidad dinámica de las subpestañas de Steam Workshop según las dependencias activas del perfil.

### Fixed
- **Preservación de Subcarpetas de Orden de Carga en PalSchema**: Corregido el enrutamiento de extracción para conservar prefijos numéricos de orden (ej.: `000_PassiveTraitExtraction`) sin crear carpetas contenedor duplicadas.
- **Prevención de Duplicación en Rutas Anidadas de UE4SS**: Resuelto el error de normalización que duplicaba rutas `Binaries\Win64\ue4ss\Mods\`.
- **Seguridad en el Inspector de Base de Datos**: Ocultadas las credenciales confidenciales de OAuth en pantalla y mejorado el formateo de configuraciones anidadas.
- **Pulido de Interfaz y Temas**: Mejorados el contraste, la visibilidad de barras de desplazamiento y la alineación en temas claro y oscuro.

---

### 💬 Comunidad y Soporte
¿Necesitas ayuda, quieres informar de un error o sugerir una nueva función? Únete a nuestra comunidad oficial en Discord:
* **Comunidad de Discord:** [Unirse al servidor de Discord (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)
* **Apoyar el Proyecto:** [Cómprame un café en Ko-fi](https://ko-fi.com/olivo28) *(o contacta por Discord para Binance Pay QR)*

---

### 📦 Instrucciones de Instalación

Puedes elegir entre la versión portable o el instalador completo:

*   **Versión Portable:** Descarga `palmodmanager.exe`. Puedes colocarlo en cualquier carpeta y ejecutarlo directamente sin instalación.
*   **Versión con Instalador:** Descarga `PalModManager_1.6.2_x64-setup.exe` y sigue el asistente de instalación.
