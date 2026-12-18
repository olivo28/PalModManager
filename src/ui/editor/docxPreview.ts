import { invoke } from '@tauri-apps/api/core';
import { marked } from 'marked';
import { escapeHtml } from '../../utils/helpers';
import { t } from '../../utils/i18n';
import { getIconSvg } from '../icons/mod';
import { showToast } from '../toast';

function sanitizeMarkdownForDocx(rawMd: string): string {
  return rawMd
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;');
}

/**
 * Renders a read-only .docx document preview inside the editor preview container.
 */
export function renderDocxPreview(
  container: HTMLElement,
  options: {
    modId: string;
    filePath: string;
    markdown: string;
    fileSizeLabel?: string;
  }
): void {
  const fileName = options.filePath.replace(/^.*[/\\]/, '');
  const safeMd = sanitizeMarkdownForDocx(options.markdown || '');
  const renderedHtml = marked.parse(safeMd, { async: false, gfm: true, breaks: false }) as string;

  container.innerHTML = `
    <div style="display:flex;flex-direction:column;height:100%;background:var(--bg-secondary);color:var(--text-primary);overflow:hidden;">
      <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;padding:12px 20px;border-bottom:1px solid var(--border);background:var(--bg-primary);flex-shrink:0;">
        <div style="display:flex;align-items:center;gap:10px;min-width:0;">
          <span style="display:inline-flex;color:var(--accent);">${getIconSvg('fileText', 'pmm-icon-md')}</span>
          <span style="font-weight:600;font-size:13px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;" title="${escapeHtml(options.filePath)}">${escapeHtml(fileName)}</span>
          <span style="font-size:10px;font-weight:600;padding:2px 8px;border-radius:4px;background:var(--bg-secondary);border:1px solid var(--border);color:var(--text-secondary);white-space:nowrap;">${escapeHtml(t('editor.docx_readonly_badge') || 'Read-only Document')}</span>
          ${options.fileSizeLabel ? `<span style="font-size:11px;color:var(--text-muted);">${escapeHtml(options.fileSizeLabel)}</span>` : ''}
        </div>
        <button id="editor-docx-open-external-btn" type="button" class="btn btn-secondary" style="font-size:11px;padding:5px 10px;display:inline-flex;align-items:center;gap:6px;white-space:nowrap;">
          ${getIconSvg('externalLink', 'pmm-icon-xs')}
          <span>${escapeHtml(t('editor.docx_open_external') || 'Open in Default App')}</span>
        </button>
      </div>
      <div style="flex:1;overflow-y:auto;width:100%;">
        <div class="editor-docx-body" style="padding:28px 36px;max-width:960px;width:100%;margin:0 auto;box-sizing:border-box;line-height:1.65;font-size:13.5px;">
          <style>
            .editor-docx-body h1, .editor-docx-body h2, .editor-docx-body h3 { color: var(--text-primary); margin: 1.2em 0 0.5em; line-height: 1.3; }
            .editor-docx-body h1 { font-size: 1.6em; border-bottom: 1px solid var(--border); padding-bottom: 6px; }
            .editor-docx-body h2 { font-size: 1.3em; }
            .editor-docx-body p { margin: 0 0 0.85em; color: var(--text-secondary); }
            .editor-docx-body ul, .editor-docx-body ol { margin: 0 0 0.9em; padding-left: 22px; color: var(--text-secondary); }
            .editor-docx-body li { margin-bottom: 4px; }
            .editor-docx-body table { width: 100%; border-collapse: collapse; margin: 1em 0; font-size: 12.5px; }
            .editor-docx-body th, .editor-docx-body td { border: 1px solid var(--border); padding: 7px 10px; text-align: left; }
            .editor-docx-body th { background: var(--bg-primary); color: var(--text-primary); font-weight: 600; }
          </style>
          ${renderedHtml}
        </div>
      </div>
    </div>
  `;

  const openExternalBtn = container.querySelector('#editor-docx-open-external-btn') as HTMLButtonElement | null;
  if (openExternalBtn) {
    openExternalBtn.addEventListener('click', async () => {
      try {
        await invoke('open_mod_file_external', {
          modId: options.modId,
          filePath: options.filePath,
        });
      } catch (err) {
        console.error('[Editor] Failed to open .docx externally:', err);
        showToast(String(err), 'error');
      }
    });
  }
}
