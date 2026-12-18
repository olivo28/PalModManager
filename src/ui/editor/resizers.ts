import { editorDom } from '../../framework';
import { getMonacoEditor } from './monaco/instance';

const MOD_PANEL_KEY = 'pmm_editor_mod_panel_width';
const FILE_TREE_KEY = 'pmm_editor_file_tree_width';

let _resizersInitialized = false;

function clampWidth(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, Math.round(value)));
}

function restorePanelWidth(panel: HTMLElement | null, storageKey: string, min: number, max: number): void {
  if (!panel) return;
  try {
    const raw = localStorage.getItem(storageKey);
    if (!raw) return;
    const parsed = Number(raw);
    if (Number.isFinite(parsed) && parsed >= min && parsed <= max) {
      panel.style.width = `${clampWidth(parsed, min, max)}px`;
    }
  } catch {
    // Ignore storage access errors
  }
}

function attachHorizontalResizer(
  handle: HTMLElement | null,
  panel: HTMLElement | null,
  storageKey: string,
  minWidth: number,
  maxWidth: number
): void {
  if (!handle || !panel) return;

  handle.addEventListener('mousedown', (downEvent: MouseEvent) => {
    if (downEvent.button !== 0) return;
    downEvent.preventDefault();

    const startX = downEvent.clientX;
    const startWidth = panel.getBoundingClientRect().width;
    let latestWidth = startWidth;

    handle.classList.add('dragging');
    document.body.style.userSelect = 'none';
    document.body.style.cursor = 'col-resize';

    const onMouseMove = (moveEvent: MouseEvent) => {
      latestWidth = clampWidth(startWidth + (moveEvent.clientX - startX), minWidth, maxWidth);
      panel.style.width = `${latestWidth}px`;
    };

    const onMouseUp = () => {
      document.removeEventListener('mousemove', onMouseMove);
      document.removeEventListener('mouseup', onMouseUp);
      handle.classList.remove('dragging');
      document.body.style.userSelect = '';
      document.body.style.cursor = '';

      try {
        localStorage.setItem(storageKey, String(latestWidth));
      } catch {
        // Ignore storage write errors
      }

      const monacoEditor = getMonacoEditor();
      if (monacoEditor) {
        monacoEditor.layout();
      }
    };

    document.addEventListener('mousemove', onMouseMove);
    document.addEventListener('mouseup', onMouseUp);
  });
}

/**
 * Initializes draggable horizontal resizers for the editor mod explorer and file tree panels.
 */
export function initEditorPanelResizers(): void {
  const modPanel = editorDom.elMaybe('editor-mod-panel');
  const fileTree = editorDom.elMaybe('editor-file-tree');

  restorePanelWidth(modPanel, MOD_PANEL_KEY, 140, 440);
  restorePanelWidth(fileTree, FILE_TREE_KEY, 150, 480);

  if (_resizersInitialized) return;
  _resizersInitialized = true;

  attachHorizontalResizer(
    editorDom.elMaybe('editor-mod-panel-resizer'),
    modPanel,
    MOD_PANEL_KEY,
    140,
    440
  );
  attachHorizontalResizer(
    editorDom.elMaybe('editor-file-tree-resizer'),
    fileTree,
    FILE_TREE_KEY,
    150,
    480
  );
}
