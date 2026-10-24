# Registro de Cambios

Todos los cambios notables de este proyecto se documentarán en este archivo.

## [1.5.1] - 2026-08-17

Este hotfix soluciona varios problemas reportados en la v1.5.0, mejora la estabilidad general e introduce una solución alternativa para el retraso en las actualizaciones de Steam Workshop. En lugar de desuscribirse y volver a suscribirse manualmente a los mods, PMM ahora consulta la API web de Steam para comprobar las marcas de tiempo en línea y permite activar la verificación de archivos de Steam directamente para forzar las descargas pendientes (bloqueando de forma segura el botón Jugar durante 2 minutos mientras Steam termina en segundo plano).

### Añadido
- **Soporte Multilingüe (i18n)**: Integración de 6 idiomas nativos (English, Español, Português, 简体中文, 日本語, 한국어) con detección automática y cambio dinámico en caliente.
- **Arrastrar y Soltar Múltiples Tarjetas**: Selecciona y mueve múltiples tarjetas de mods simultáneamente hacia carpetas o a la raíz.
- **Modal Acerca de y Legal**: Nuevo modal informativo accesible desde el logo de la barra lateral con licencias, créditos y términos.
- **Identidad Visual Oficial de la App**: Integración del logotipo oficial de PMM en toda la aplicación, barra de tareas y bandeja del sistema.
- **Copia de Seguridad de Seguridad Automática al Iniciar**: PMM crea automáticamente una copia de seguridad con marca de tiempo de las dependencias del juego (binarios y configuraciones de UE4SS / PalSchema) al iniciarse para evitar la corrupción de archivos.
- **Verificación de Dependencias Previa al Lanzamiento**: El inicio del juego comprueba la integridad de UE4SS y PalSchema antes de arrancar.
- **Soporte para Mods Híbridos Desactivados**: Seguimiento de estado persistente para mods híbridos desactivados entre sesiones.
- **Actualizaciones y Verificación de Steam Workshop**: Comprobaciones de marcas de tiempo en línea y activación directa de la validación de archivos de Steam para forzar descargas pendientes.
- **Menús Contextuales de Biblioteca Separados**: Acciones distintas y comprobadores de actualizaciones para las pestañas de Biblioteca Local y Workshop.

### Modificado
- **Arrastrar y Soltar por Puntero**: Rediseño completo de la mecánica de arrastre mediante capturas de puntero para evitar conflictos de soltado del navegador.
- **Diseño del Instalador**: Etiquetas compactas para el alternador de modo y dimensionamiento adaptable en los diálogos de instalación.
- **Clonación de Perfiles**: Duplicación completa incluyendo estados de mods desactivados y capturas de configuración.

### Corregido
- **Bloqueo al Instalar desde la Biblioteca**: Solucionado un error de referencia DOM al instalar mods desde la biblioteca local.
- **Force Load Order de PalSchema**: Resuelta la creación duplicada de uniones NTFS y la limpieza de uniones residuales.
- **Limpieza de Almacenamiento**: Eliminación adecuada de directorios de almacenamiento residuales al desinstalar mods PalSchema o Híbridos.
- **Despliegue de Dependencias de Workshop**: Corregida la sobrescritura de archivos para dependencias actualizadas de Workshop en carpetas del juego.
- **Pulido General**: Corregido el parpadeo de ventana oscura al iniciar, fugas de aislamiento entre perfiles y notificaciones duplicadas.

---

## [1.5.0] - 2026-08-13

### Añadido
- **Sistema de Archivos Reactivo en Tiempo Real**: Observador de alto rendimiento (`notify`) que monitoriza todas las carpetas de mods (`Mods`, `Paks`, `PalSchema`, `NativeMods`, `mods-library`).
- **Editor de Configuración con Recarga en Vivo**: Recarga automática de archivos en tiempo real cuando se modifican externamente (ej. en VS Code o Notepad) y actualización del resaltado de sintaxis.
- **Actualización Dinámica del Árbol de Archivos**: Creación, eliminación y cambio de nombre de archivos fuera de PMM actualizan inmediatamente el árbol del editor.
- **Integración Nativa con Steam Workshop**: Escaneo, gestión e integración con `PalModSettings.ini` para mods de Steam Workshop (`NativeMods`).
- **Alertas y Distintivos de Nuevos Mods**: Notificaciones en vivo y distintivos animados `✨ NUEVO` mostrados en mods recién suscritos durante sus primeros 10 minutos.
- **Notificaciones de Actualización Automática**: El observador en segundo plano avisa cuando Steam descarga actualizaciones para mods suscritos.
- **Actualizaciones Seguras de Workshop**: Acción de actualización con un solo clic y fusión inteligente de configuraciones para conservar ajustes personalizados.
- **Tarjetas de Mod Unificadas**: Múltiples versiones del mismo mod se consolidan en una sola tarjeta con selector desplegable interactivo (`v1.4`, `v1.3`, `v1.2`).
- **Acciones y Distintivos Dinámicos**: Transiciones instantáneas de botones (`Instalar`, `Actualizar`, `Revertir`, `Reinstalar`) y distintivos de estado según la versión seleccionada.
- **Eliminación Selectiva en Biblioteca**: El botón `✕` elimina únicamente el archivo de la versión seleccionada sin borrar las demás.
- **Distintivos de Actualización Local**: La pestaña Mods detecta si existe una versión más nueva en tu biblioteca local y muestra el distintivo `▲ Actualizar (vX.X)`.
- **Actualización Local con un Clic**: Clic derecho `⚡ Actualizar Mod (vX.X)` para desplegar archivos locales al instante sin volver a descargar.
- **Confirmación al Instalar Dependencias**: Avisos de seguridad antes de descargar o actualizar UE4SS o PalSchema para evitar clics accidentales.
- **Selector de Modo Persistente**: Alternador interactivo `[ Actualizar ] | [ Instalar como Nuevo ]` en el modal de instalación.

### Modificado
- **Modularización del Código**: Refactorización arquitectónica profunda dividiendo vistas frontend y comandos backend en subsistemas modulares de dominio para acelerar la carga y estabilidad.

### Corregido
- **Sincronización en Biblioteca**: Actualización instantánea del estado de la biblioteca al instalar y corrección del desajuste de selección en operaciones por lotes.

---

### 💬 Comunidad y Soporte
¿Necesitas ayuda, quieres reportar un error o sugerir una nueva función? Únete a nuestra comunidad oficial de Discord:
* **Comunidad de Discord:** [Unirse al Servidor de Discord (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)

---

### 📦 Instrucciones de Instalación

Puedes elegir entre la versión portátil o el instalador completo:

*   **Versión Portátil:** Descarga `palmodmanager.exe`. Puedes colocarlo en cualquier carpeta y ejecutarlo directamente sin instalación previa.
*   **Versión con Instalador:** Descarga `PalModManager_1.5.1_x64-setup.exe` y sigue el asistente de instalación para instalar la aplicación en tu sistema.
