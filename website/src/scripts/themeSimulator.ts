export interface ThemePreset {
  id: string;
  name: string;
  mode: 'dark' | 'light';
  colors: {
    accent: string;
    bgPrimary: string;
    bgSecondary: string;
    bgSidebar: string;
    bgCard: string;
    border: string;
    textPrimary: string;
    textSecondary: string;
  };
  sidebarBgUrl?: string;
}

export const PRESETS: Record<string, ThemePreset> = {
  dark: {
    id: 'dark',
    name: 'Palworld Slate (Dark)',
    mode: 'dark',
    colors: {
      accent: '#0078d4',
      bgPrimary: '#1e1e1e',
      bgSecondary: '#252526',
      bgSidebar: '#181818',
      bgCard: '#2d2d2d',
      border: '#3c3c3c',
      textPrimary: '#cccccc',
      textSecondary: '#969696',
    },
  },
  light: {
    id: 'light',
    name: 'Clean Slate (Light)',
    mode: 'light',
    colors: {
      accent: '#0284c7',
      bgPrimary: '#f8fafc',
      bgSecondary: '#f1f5f9',
      bgSidebar: '#e2e8f0',
      bgCard: '#ffffff',
      border: '#cbd5e1',
      textPrimary: '#0f172a',
      textSecondary: '#475569',
    },
  },
  midnight: {
    id: 'midnight',
    name: 'Midnight Obsidian',
    mode: 'dark',
    colors: {
      accent: '#6366f1',
      bgPrimary: '#090d16',
      bgSecondary: '#0f172a',
      bgSidebar: '#06090f',
      bgCard: '#1e293b',
      border: '#334155',
      textPrimary: '#f8fafc',
      textSecondary: '#94a3b8',
    },
  },
  cyberpunk: {
    id: 'cyberpunk',
    name: 'Cyberpunk Neon',
    mode: 'dark',
    colors: {
      accent: '#00b4d8',
      bgPrimary: '#0d0f18',
      bgSecondary: '#151926',
      bgSidebar: '#090a10',
      bgCard: '#1b2133',
      border: '#2e3a59',
      textPrimary: '#f0f6fc',
      textSecondary: '#79c0ff',
    },
  },
  sakura: {
    id: 'sakura',
    name: 'Sakura Blossom',
    mode: 'dark',
    colors: {
      accent: '#ec4899',
      bgPrimary: '#181119',
      bgSecondary: '#241825',
      bgSidebar: '#120c13',
      bgCard: '#2e1e30',
      border: '#4a284e',
      textPrimary: '#fdf2f8',
      textSecondary: '#f472b6',
    },
  },
  amber: {
    id: 'amber',
    name: 'Palworld Amber',
    mode: 'dark',
    colors: {
      accent: '#f59e0b',
      bgPrimary: '#14100c',
      bgSecondary: '#1f1913',
      bgSidebar: '#0d0a07',
      bgCard: '#29211a',
      border: '#443528',
      textPrimary: '#fef3c7',
      textSecondary: '#d97706',
    },
  },
};

let activePresetId = 'amber';
let sidebarOpacity = 0.25;
let sidebarBlur = 0;

export function applySimulatorTheme(presetId: string): void {
  const preset = PRESETS[presetId];
  if (!preset) return;
  activePresetId = presetId;

  const mockWindow = document.querySelector<HTMLElement>('.mock-window');
  if (!mockWindow) return;

  const c = preset.colors;
  mockWindow.style.setProperty('--sim-bg-canvas', c.bgPrimary);
  mockWindow.style.setProperty('--sim-bg-surface-0', c.bgSecondary);
  mockWindow.style.setProperty('--sim-bg-sidebar', c.bgSidebar);
  mockWindow.style.setProperty('--sim-bg-card', c.bgCard);
  mockWindow.style.setProperty('--sim-border', c.border);
  mockWindow.style.setProperty('--sim-text-primary', c.textPrimary);
  mockWindow.style.setProperty('--sim-text-secondary', c.textSecondary);
  mockWindow.style.setProperty('--sim-accent', c.accent);
  mockWindow.style.setProperty('--sim-accent-dim', `${c.accent}24`);

  document.querySelectorAll<HTMLButtonElement>('.preset-btn').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.preset === presetId);
  });
}

export function updateWallpaperSettings(opacity: number, blur: number): void {
  sidebarOpacity = opacity;
  sidebarBlur = blur;
  const mockWindow = document.querySelector<HTMLElement>('.mock-window');
  if (!mockWindow) return;

  mockWindow.style.setProperty('--sim-sidebar-opacity', String(opacity));
  mockWindow.style.setProperty('--sim-sidebar-blur', `${blur}px`);
}

export function exportThemeJson(): void {
  const current = PRESETS[activePresetId];
  if (!current) return;

  const exportPayload = {
    version: 1,
    id: `custom_${current.id}`,
    name: current.name,
    isBuiltin: false,
    mode: current.mode,
    colors: {
      accent: current.colors.accent,
      accentHover: current.colors.accent,
      accentDim: `${current.colors.accent}26`,
      bgPrimary: current.colors.bgPrimary,
      bgSecondary: current.colors.bgSecondary,
      bgTertiary: current.colors.bgSidebar,
      bgCard: current.colors.bgCard,
      border: current.colors.border,
      textPrimary: current.colors.textPrimary,
      textSecondary: current.colors.textSecondary,
      textMuted: '#6e6e6e',
      success: '#22c55e',
      warning: '#ffaa00',
      danger: '#ff5f56',
      info: '#00bcff',
    },
    images: {
      appBackground: null,
      appBackgroundOpacity: 0.15,
      appBackgroundBlur: 0,
      appBackgroundFit: 'cover',
      sidebarBackground: null,
      sidebarBackgroundOpacity: sidebarOpacity,
      sidebarBackgroundBlur: sidebarBlur,
      editorBackground: null,
      editorBackgroundOpacity: 0.15,
      editorBackgroundPosition: 'bottom-right',
    },
  };

  const blob = new Blob([JSON.stringify(exportPayload, null, 2)], { type: 'application/json' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = `${current.id}.pmmtheme.json`;
  a.click();
  URL.revokeObjectURL(url);
}

export function initSimulator(): void {
  const win = document.querySelector<HTMLElement>('.mock-window');
  if (!win || win.dataset.simBound === 'true') return;
  win.dataset.simBound = 'true';

  document.querySelectorAll<HTMLButtonElement>('.preset-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      const preset = btn.dataset.preset;
      if (preset) applySimulatorTheme(preset);
    });
  });

  const opacityInput = document.querySelector<HTMLInputElement>('#sim-opacity');
  const opacityVal = document.querySelector<HTMLSpanElement>('#sim-opacity-val');
  opacityInput?.addEventListener('input', () => {
    const val = Number(opacityInput.value) / 100;
    if (opacityVal) opacityVal.textContent = `${opacityInput.value}%`;
    updateWallpaperSettings(val, sidebarBlur);
  });

  const blurInput = document.querySelector<HTMLInputElement>('#sim-blur');
  const blurVal = document.querySelector<HTMLSpanElement>('#sim-blur-val');
  blurInput?.addEventListener('input', () => {
    const val = Number(blurInput.value);
    if (blurVal) blurVal.textContent = `${val}px`;
    updateWallpaperSettings(sidebarOpacity, val);
  });

  document.querySelector('#sim-export-btn')?.addEventListener('click', exportThemeJson);
  applySimulatorTheme('amber');
}

if (typeof document !== 'undefined') {
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', () => {
      if (document.querySelector('.mock-window')) initSimulator();
    });
  } else {
    if (document.querySelector('.mock-window')) initSimulator();
  }
}
