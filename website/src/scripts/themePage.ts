import { initSimulator } from './themeSimulator';

export function initThemePage(): void {
  if (document.querySelector('.mock-window')) {
    initSimulator();
  }
}
