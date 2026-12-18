# Changelog

All notable changes to this project will be documented in this file.

## [1.7.4] - 2026-12-17

### Added
- **Native Auto-Updater**: Cross-platform updates via GitHub Releases with live progress and a sidebar update indicator.
- **In-App Changelog Viewer**: Filterable, searchable release notes in 6 languages accessible from the sidebar and About dialog.
- **Smart SaveGame & World Installer**: Auto-detects `Level.sav` world archives with isolated 32-char Hex slots and pre-overwrite backups.
- **Editor `.docx` Viewer, Sticky Search & Resizable Panels**: Safe read-only `.docx` preview, 1-click external open, sticky file filter, and draggable panel dividers.
- **Redesigned Website & GitHub Pages Portal**: High-contrast SPA portal with clean URLs, Theme Studio, technical specs, legal/credits page, and 6-language support.

### Changed
- **Delta Profile Switching (Zero-IO)**: Keeps shared mods untouched on disk when switching profiles for near-instant transitions.
- **Xbox Game Pass Launch & Multi-Drive Detection**: 5-tier WinGDK launch fallback and expanded `.GamingRoot` / `ModifiableWindowsApps` drive detection.
- **Editor & Dump Sync Polish**: Folder icons for mods, document icons for text/`.docx` files, and automatic Steam library detection for UE4SS dumps.
- **Linux Wayland, Mesa EGL & DMA-BUF Hardening**: Excludes conflicting AppImage graphics libs and sets `WEBKIT_DISABLE_DMABUF_RENDERER=1` on Nvidia/Wayland.
- **Security Hardening**: Blocks path traversal (`..`) in profile/vault operations, redacts OAuth tokens in logs, and sanitizes HTML previews.

### Fixed
- **Profile Switching Mod Loss (`switch_profile`)**: Prevents active mods from being wiped without backup when switching to empty profiles and resolves `.pmm.json` sidecar IDs.
- **Multi-Hybrid Routing & PalSchema Discovery ("Palvolve")**: Preserves UE4SS `dlls/` and `Scripts/` subfolders and discovers `PalSchema/mods/<folder>` dynamically.
- **FOMOD Multi-Step `Recommended`, `SelectAtMostOne` & i18n**: Preserves `Recommended` choices across steps, allows unchecking `SelectAtMostOne` groups, and translates wizard UI.
- **Nexus `nxm://` Thumbnail & Cancel Toast**: Forwards mod cover images on `nxm://` installs and fixes the false success toast when cancelling.
- **Stale PAK Detection & `source_zip` Consistency**: Preserves `source_zip` metadata across updates and library installs so PAK mods aren't falsely marked stale.
- **Hybrid Workshop Companion PAK Routing ("Pal Work Priority")**: Sweeps and routes companion `.pak` files in `LogicMods/` when workshop rules only declare UE4SS.

---

## [1.7.3] - 2026-10-10

### Added
- **Crash Doctor Forensic Diagnostic Suite**: Integrated diagnostic tab in the Scanner suite featuring real-time crash interception, a pure-Rust binary minidump (`.dmp`) parser, Unreal Engine assertion extraction, crashed callstack frame tokenization, loaded modules memory inspection, and high-level incident origin classification (`pak_mod`, `ue4ss`, `game_engine`, `out_of_memory`, `directx`, `overlay`).
- **Centralized Keyboard Shortcuts Hub**: Modular, single-source-of-truth shortcuts subsystem (`src/features/shortcuts/`) with an interactive configuration hub in Settings, key combination recording, conflict detection, single and global resets, and dynamic shortcut badges reflected across all right-click context menus.
- **Theme Studio & Dynamic Custom Theming**: 16-color theme palette customization suite with live real-time CSS reflection, custom `.pmmtheme.json` import/export, automatic Monaco Code Editor theme synchronization (`pmm-dark`, `pmm-light`, `pmm-custom`), and an interactive visual framing adjuster for app, sidebar, and editor watermark artwork.
- **Multi-Drive Game Path Auto-Detection**: Reactive scanner detecting Palworld installations across all drive letters (Steam `libraryfolders.vdf` and Xbox Game Pass) with real-time path validation and 1-click auto-detect in Settings.
- **Save Health Doctor Clean Snapshot Quick Recovery**: Automatic detection of pre-mod clean snapshots with a 1-click restore action directly in the hazard inspector.
- **Nexus ID & URL Direct Jump**: Direct installation and discovery by pasting numeric Nexus Mod IDs or mod URLs into Discover search or the main Mods right-click context menu.

### Changed
- **Vector Icon Modernization**: Replaced all raw unicode emojis and placeholder symbols across views, navigation bars, modals, status bars, and context menus with clean SVG vector icons inheriting theme typography colors.
- **FOMOD Installation Wizard Overhaul**: Redesigned wizard with theme design tokens, top-aligned option inputs, 110×75px variant preview cards with an interactive lightbox viewer, and an interactive sidebar timeline stepper.
- **Runtime User Config Preservation**: Mod updates now automatically recognize, snapshot, and retain runtime-generated user settings files (`.ini`, `.cfg`, `.toml`, `.yaml`, `.lua`, and persistent storage folders) instead of purging them as stale files.
- **Light Theme Contrast & Surfaces**: Overhauled light mode styling with elevated card surfaces, high-contrast borders, WCAG-compliant typography, and early splash screen theme injection to prevent startup flickering.

### Fixed
- **Download Queue False "CANCELLED" Status**: Resolved callback clobbering in installer modals and FOMOD completion handshakes that previously marked successful downloads as cancelled.
- **Nexus Multi-File Coexistence**: Fixed collisions when installing multiple optional downloads from the same Nexus mod page, ensuring files coexist independently without overwriting siblings.
- **Save Health Doctor Snapshot Restoration**: Snapshot rollback now comprehensively restores `Level.sav`, `LocalData.sav`, `LevelMeta.sav`, and the complete `Players/` character directory, preventing player inventory and guild desynchronization.
- **MapObject Polymorphic Struct Safety**: Guarded Unreal Engine 5 level actor models against invalid byte patches, preventing corrupted world errors on uninstalled mod structures.
- **Detail Panel State Preservation**: Toggling a mod's enabled state or individual `.pak` components in the Technical tab preserves the active tab and scroll position instead of resetting to the Info tab.
- **Config Editor Find Widget**: Fixed `Ctrl+F` and context menu Find functionality within the Monaco script and configuration editor.

---

## [1.7.2] - 2026-09-22

### Added
- **Interactive FOMOD Installation Wizard**: Step-by-step modular assistant with image previews, MO2-style choice memory for updates/reinstalls (`🟢 PREVIOUSLY SELECTED`), retroactive choice deduction from disk, multi-encoding support (UTF-16LE/BE, UTF-8 BOM), and tri-source consensus versioning.
- **TOS-Compliant Profile Sharing (`.pmmprofile`)**: Lightweight, copyright-safe profile export sharing only mod metadata, load orders, and user config deltas without redistributing third-party binaries. Includes a missing mods resolver with direct download links and an auto-applying floating helper.
- **Steam Workshop Bridge ("Artificial Workshop Mods")**: Register local and Nexus mods directly into Palworld's native in-game Steam Workshop menu (`Mods/PalModSettings.ini`).
- **Direct Nexus Mods Integration**: Endorse, track, and manage mods directly from the app with instant local caching and new Tracked/Endorsed library filter tabs.
- **Save Health Doctor & GVAS Deep Scanner**: Structural savegame validation against compiled engine catalogs to detect corrupted parameters, orphaned bases, and missing asset references, with atomic world repair and 1-click backup restore.
- **Real-Time UE4SS Log Viewer**: Live streaming log viewer with severity filtering (`info`, `warning`, `error`, `crash`, `mod`), search, line numbers, and direct navigation into the code editor.
- **Native Dynamic UI Scaling (100% Zero-Zoom)**: Fluid proportional scaling (`--ui-scale`) across all views, dialogs, and Monaco editor with Settings slider (85%–140%) and universal hotkeys (`Ctrl +`, `Ctrl -`, `Ctrl 0`).
- **Conflict Scanner ⇄ Monaco Editor Bridge**: Scan diagnostics display directly in Monaco's Problems panel, and in-editor fixes automatically resolve scanner warnings in real-time with non-rotating immutable backups (`.bak`).
- **Headless Worker Process (`--pmm-worker`)**: Dedicated background worker for heavy tasks like deep save scans and sanitization, keeping the interface completely fluid.
- **Reinstall Mod Context Menu Action**: 1-click reinstall from the local library to easily re-trigger FOMOD wizards or restore pristine mod states.

### Changed
- **Clean-Slate Update Pipeline**: Automatically snapshots user configurations and purges obsolete or renamed files from disk when updating directory-based mods (UE4SS and PalSchema), preventing duplicate schema conflicts.
- **Dynamic Zero-Recompile Resource Resolution**: Engine catalogs and mappings now resolve dynamically from manifests and disk discovery without hardcoded build IDs.
- **Linux AppImage Optimization**: Recompressed Linux AppImages with Zstandard (zstd) and removed redundant multimedia frameworks for a substantially lighter bundle.
- **Enhanced Scrollbars**: Widened vertical scrollbars with high-contrast semi-transparent thumb styling across dark and light themes.
- **Active Mods Launch Logging**: Launching Palworld logs an exhaustive, numbered list of active mods, versions, and types into `palmodmanager.log` and console.

### Fixed
- **Same-Nexus-ID Mod Conflicts**: Fixed false conflict detection blocking sequential installation and re-enabling of multi-file mods sharing the same Nexus page ID (e.g. Renamon body variants) by verifying physical disk identity.
- **Orphaned Config Files on Update / Clean Slate**: Previous ghost configs are cleanly purged from disk and snapshots when a newer release drops bundled config files (e.g. SmartPause 1.3.14).
- **PalSchema Internal Files Misclassified as Configs**: Excluded internal `.json` and `.jsonc` blueprint and table files inside PalSchema directories (`blueprints`, `tables`, `schemas`, `templates`) from config archiving and diff alerts.
- **Cross-Platform Linux & SteamOS Stability**: Replaced Windows drive letter backslash globs in asset scope with universal scope, eliminating startup crashes on Linux (Issue #12), fixed non-Windows game launching via official `steam://run/1623730` URI, and decoupled AppImage `LD_LIBRARY_PATH`.
- **Xbox Game Pass Nested `Content\` Directory**: Canonical game root discovery automatically handles Microsoft Store wrapper layouts (`Palworld\Content\Pal\...`).
- **Mod Library Rollback & Metadata Retention**: Prevented Nexus API latest version from overwriting user-selected rollback versions, and prevented empty string overrides from wiping thumbnails, authors, and descriptions.
- **PalSchema Profile Sync**: Fixed `PalSchema ✕` false-uninstalled status when switching profiles via vault-aware sync and live runtime checks.
- **UE4SS Log Viewer Error Truncation**: Large log files (>2000 lines) no longer discard early startup errors or crash entries during truncation.
- **Monaco Editor Ghost "Unsaved Changes"**: Keyed file buffers by `modId::filePath` and purged buffers on mod uninstall, eliminating bogus unsaved changes alerts.
- **Floating Download Tray Positioning**: Reanchored the NXM download tray to the bottom-left, keeping Monaco editor Save and Revert buttons fully accessible.
- **OAuth CSRF Security**: Hardened Nexus OAuth callback with mandatory strict CSRF `state` parameter verification.
- **Safe Hook Detection**: Enhanced hook scanner to recognize defensive Lua wrappers (`safeRegisterHook`, `safeNotifyOnNewObject`) without false positives.

---

## [1.7.1] - 2026-09-09

### Added
- **In-Place Pak Tweaker & Binary Asset Editor**: Directly inspect and modify cooked Unreal Engine properties and DataTable cells inside packed `.pak` mod archives without external tools.
  - **Pristine Safety Backups**: Automatically creates an untouched `.original.bak` copy before the first modification, guaranteeing 1-click rollback anytime.
  - **Interactive DataTable Grid Viewer**: Dedicated tab displaying item stats, drop rates, and pal parameters in a clean searchable table with inline cell editing (`✏️`).
  - **Live Blueprint CDO Comparative Diff**: 5-column table displaying Property Name, Type, Vanilla Default, Mod Value, and 1-click reset to vanilla, showing exactly what a mod changes compared to the unmodded game.
  - **3-Way Noise Filter Toolbar**: Switch instantly between `[ 🎯 Editable Tweaks ]`, `[ ⚡ All Raw Deltas ]`, and `[ 📋 All Properties ]` to focus on what matters.
- **Dedicated Engine Development Resources Hub**: Independent `🛠️ Dev Resources` settings tab with an obsidian Master Manifest banner showing Steam Build ID, game version, and resource counts. Provides a unified 9-resource dashboard for Unreal Mappings (`.usmap`), C++ SDK headers (`Pal.hpp`), property mappings (`.jmap`), and automated dump tools.
- **Per-Profile Mod Library Isolation**: The Local Library now strictly respects your active profile. Mods installed in other profiles cleanly display as "Not Installed" with an active "Install to Profile" button.
- **Steam Workshop Integration Enhancements**:
  - Workshop library cards now show genuine mod version numbers from `Info.json` instead of "unknown", eliminating spurious update warnings.
  - Workshop cards display per-profile installation state with dedicated "Install to Profile" and "Remove from Profile" (🗑️) buttons.
  - Safe removal guards Steam Workshop directories: removing a workshop mod detaches it from the active profile and unlinks runtime junctions without deleting the subscribed files from Steam.
  - Steam Workshop support is strictly restricted to Steam installations (cleanly disabled on Xbox / Game Pass).
- **Monaco Code Editor & IntelliSense**: Full-featured in-app code editor with Palworld C++ reflection autocomplete, live game Blueprints autocompletion (>20,000 classes extracted directly from game paks), PalSchema DataTables & Row autocompletion (423 tables, 149k rows), live diagnostics dock, 1-click QuickFixes, and in-editor file/folder creation.
- **Custom Mod Notes**: Write and save personal notes, load order reminders, and custom keybindings directly on any mod card via the detail panel and context menu.
- **Dual UE4SS Activation Mode**: Choose between standard folder isolation (`enabled.txt`) and direct `mods.txt` control, with clean category formatting.
- **USMAP Reflection Explorer**: Browse and inspect Palworld engine structs, classes, enums, and properties directly in the Database Inspector (`🗄 DB`).
- **C++ SDK Manager**: Manage and index Palworld SDK headers in Settings with 1-click cloud sync and local folder import.
- **Conflict Mitigation & Hotkey Tools**: 1-click disable/edit actions on conflict cards and intelligent hotkey collision detection with automatic rebind recommendations.
- **Mod Packer Enhancements**: Hierarchical tree-table file list view, Vortex folder preset, and 1-click dual packaging for Steam and Xbox.
- **Full 6-Language Localization**: Complete translation coverage across all new tools, editor features, and menus (English, Spanish, Portuguese, Simplified Chinese, Japanese, Korean).

### Changed
- **Editor Canvas & Performance**: Clean full-height editor workspace with native keyboard shortcuts (`Ctrl + S`, `Shift + Alt + F`) and zero-latency mod switching.
- **Database & USMAP Performance**: Significantly faster search response times, lower memory overhead, and smooth scrollable layouts.
- **Non-Destructive `mods.txt` Handling**: Preserves custom comments, headers, and manual load orders cleanly during profile sync.
- **Codebase Optimization & Architecture**: Modularized core subsystems to keep all source files lean, testable, and under strict line count limits.

### Fixed
- **Precise Line Navigation**: Clicking "Edit" or "Preview" in diagnostics now jumps straight to the exact script line with a brief highlight.
- **Nexus Details Modal**: Fixed unresponsiveness when clicking "Update Mod" on installed mods.
- **Engine Reflection & Hook Diagnostics**: Improved C++ method parsing and eliminated false-positive warnings on Blueprint assets.
- **Steam Workshop & Profile Stability**: Fixed 0-mod counts, toggle sync in `PalModSettings.ini`, Workshop PalSchema detection, and cross-profile state preservation.
- **Archive & Routing Handlers**: Fixed installation errors for `.7z`/`.rar` files and corrected misrouted files for Hybrid and Altermatic mods.
- **Workshop Auto-Add Rescan**: Prevented background mod scanners from automatically re-adding detached Workshop mods back into active profiles.
- **UI & Translations**: Cleaned up bulk selection labels, deduplicated folder buttons, and resolved missing translation keys.

---

## [1.7.0] - 2026-08-31

Thanks to the low volume of bug reports this past week, I had the dedicated time to tackle several things that were on my todo list and finish implementing them! Many of them are now implemented, though some have not been 100% field-tested yet. However, the core foundation for many new and very useful features is now ready.

### Added
- **Full Altermatic & UniPalUI Framework Support**: Complete out-of-the-box support for Altermatic runtime replacer mods and UniPalUI, automatically routing `.pak` files to `~mods/` and configs to `SwapJSON/`, managing full physical enable/disable lifecycles per profile, and keeping `_LoadList.json` synchronized automatically.
- **PMM World Backups Vault**: Manage and restore PalModManager world backups with 1-click safety restoration.
- **Co-op Profile Packs**: Export and import complete mod setups with dependencies and configs in a single `.zip` / `.pmmprofile`.
- **Config Merge & Backup Diff**: Visual side-by-side file comparison with smart merge that preserves custom settings during updates.
- **Dependency Version Vault**: Archive and rollback UE4SS and PalSchema versions with 1-click, preserving mod configs.
- **PMM-Core Engine**: Ultra-fast reactive framework with typed DOM elements and instant UI response times.
- **Download Speed & ETA**: Live download speed (`⚡ MB/s`) and remaining time in the Nexus queue.
- **Save Health Doctor**: Detect and clean orphaned mod classes to fix loading crashes, with world settings inspector.
- **Deep Pak & UAsset Inspector**: Pure-Rust inspection of `.pak` files, `.uasset` / `.uexp`, and binary assets.
- **GPU Texture Inspector**: View mod textures and images directly inside the app with channel filters and PNG export.
- **Library Mod Rollback**: Keep older downloaded mod versions to rollback updates anytime with 1-click.
- **Nexus Creator Badges**: Added Mod Author badge and total accumulated download counters.
- **Enhanced Code Editor**: Auto-indentation, line/column counter, and syntax highlighting for various file formats.
- **Unreal Engine Schema Mappings (.usmap)**: Pure-Rust USMAP v4 parser and dynamic GitHub synchronization engine for deep cooked asset inspection and DataTable decoding with offline Steam ACF build detection.
- **Manual Compatibility Patch Builder (Beta)**: Resolve overlapping `.pak` asset collisions by selecting winning assets and compiling unified priority patches (`zzz_PMM_Patch_*_P.pak`) with native `repak` and `retoc`. *(Experimental testing; compatibility depends on mod structure and companions)*.
- **Conflict & Collision Scanner**: Multi-layer detection of Pak asset collisions, PalSchema table collisions, and Lua hook collisions.
- **Xbox Game Pass (IoStore) Support**: Built-in IoStore (`.utoc`/`.ucas`) conversion and detection.
- **Virtual Folder Startup Modes**: Configurable folder behavior on startup (Expanded, Collapsed, Remember).

### Changed
- **Zero-Freeze Async Profile Switching**: Instantaneous profile switching powered by zero-copy NTFS hard-link fast paths and background async execution without UI locking.
- **Faster Startup**: Streamlined initialization and eliminated background rescan lag.
- **Modular Codebase**: Decoupled monolithic files into clean, maintainable domain modules.
- **Instant Settings**: UI toggles now apply immediately without reloading.
- **Streamlined UI**: More compact layouts for installer preview cards and savegame world lists.
- **Structured Logging**: Standardized dual-layer frontend and backend logging.

### Fixed
- **Watcher Storms**: Paused filesystem watchers during profile switches to avoid duplicate rescans.
- **UE4SS Update Checks**: Fixed asset timestamp detection for GitHub releases with updated binaries.
- **Modal Layering**: Fixed toast alerts appearing behind open modals.
- **Database Hygiene**: Prevented redundant database disk writes when metadata is unchanged.
- **Translation Keys**: Audited and fixed missing and duplicate translation keys.

---

### 💬 Community & Support
Need help, want to report a bug, or suggest a new feature? Join our official Discord community:
* **Discord Community:** [Join Discord Server (AHTDAUwm77)](https://discord.gg/AHTDAUwm77)
* **Support the Project:** [Buy me a coffee on Ko-fi](https://ko-fi.com/olivo28) *(or contact on Discord for Binance Pay QR)*

---

### 📦 Installation Instructions

You can choose between the portable version or the full installer:

*   **Portable Version:** Download `palmodmanager.exe`. You can place it in any folder and run it directly without installation.
*   **Installer Version:** Download `PalModManager_1.7.4_x64-setup.exe` and follow the setup wizard to install the application on your system.
