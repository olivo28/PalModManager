import type { RunningDistribution } from '../../../api/updater';
import { t } from '../../../utils/i18n';

/**
 * Maps a RunningDistribution enum to a clear user-facing label
 */
export function formatDistributionLabel(dist: RunningDistribution): string {
  switch (dist) {
    case 'windows_setup':
      return t('updater.dist_windows_setup') || 'Windows Setup (x64)';
    case 'windows_portable':
      return t('updater.dist_windows_portable') || 'Windows Portable (Self-Contained)';
    case 'linux_appimage':
      return t('updater.dist_linux_appimage') || 'Linux AppImage (amd64)';
    case 'linux_deb':
      return t('updater.dist_linux_deb') || 'Linux Debian Package (.deb)';
    case 'macos_dmg':
      return t('updater.dist_macos_dmg') || 'macOS Disk Image (.dmg)';
    default:
      return t('updater.dist_unknown') || 'Desktop Release';
  }
}

/**
 * Escapes HTML entities to prevent XSS
 */
function escapeHtml(str: string): string {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

/**
 * Converts basic GitHub release notes markdown to clean HTML
 */
export function formatReleaseNotesMarkdown(markdown: string): string {
  if (!markdown || !markdown.trim()) {
    return `<p class="updater-notes-empty">${t('updater.no_release_notes') || 'No release notes provided for this version.'}</p>`;
  }

  const lines = markdown.split(/\r?\n/);
  const out: string[] = [];
  let inList = false;

  for (const rawLine of lines) {
    const line = rawLine.trim();

    if (!line) {
      if (inList) {
        out.push('</ul>');
        inList = false;
      }
      continue;
    }

    // Headers
    if (line.startsWith('### ')) {
      if (inList) {
        out.push('</ul>');
        inList = false;
      }
      out.push(`<h3>${escapeHtml(line.slice(4))}</h3>`);
      continue;
    }

    if (line.startsWith('## ')) {
      if (inList) {
        out.push('</ul>');
        inList = false;
      }
      out.push(`<h2>${escapeHtml(line.slice(3))}</h2>`);
      continue;
    }

    if (line.startsWith('# ')) {
      if (inList) {
        out.push('</ul>');
        inList = false;
      }
      out.push(`<h1>${escapeHtml(line.slice(2))}</h1>`);
      continue;
    }

    // List items (- or *)
    if (line.startsWith('- ') || line.startsWith('* ')) {
      if (!inList) {
        out.push('<ul>');
        inList = true;
      }
      const itemText = formatInlineMarkdown(line.slice(2));
      out.push(`<li>${itemText}</li>`);
      continue;
    }

    // Standard paragraph line
    if (inList) {
      out.push('</ul>');
      inList = false;
    }
    out.push(`<p>${formatInlineMarkdown(line)}</p>`);
  }

  if (inList) {
    out.push('</ul>');
  }

  return out.join('\n');
}

/**
 * Formats inline bold (**text**), code (`code`), and links [text](url)
 */
function formatInlineMarkdown(text: string): string {
  let safe = escapeHtml(text);

  // Bold: **text**
  safe = safe.replace(/\*\*(.*?)\*\*/g, '<strong>$1</strong>');

  // Inline code: `code`
  safe = safe.replace(/`([^`]+)`/g, '<code>$1</code>');

  return safe;
}
