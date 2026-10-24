import type { ChangelogItem, ChangelogSection, ChangelogSectionType, VersionRelease } from './types';

/**
 * Escapes unsafe HTML characters to prevent XSS
 */
export function escapeHtml(str: string): string {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

/**
 * Converts inline markdown tokens (**bold**, `code`, [link](url)) into sanitized HTML
 */
export function formatInlineMarkdown(text: string): string {
  // First escape raw HTML
  let out = escapeHtml(text);

  // Bold: **text** or __text__
  out = out.replace(/\*\*(.+?)\*\*/g, '<strong class="changelog-bold">$1</strong>');
  out = out.replace(/__(.+?)__/g, '<strong class="changelog-bold">$1</strong>');

  // Inline code: `code`
  out = out.replace(/`([^`]+)`/g, '<code class="changelog-inline-code">$1</code>');

  // Links: [label](url)
  out = out.replace(/\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)/g, '<a href="$2" target="_blank" rel="noopener noreferrer" class="changelog-link">$1</a>');

  return out;
}

/**
 * Classifies a markdown section title (e.g. "### Added", "### Añadido", "### 新增") into standard types across all 6 languages
 */
function classifySection(title: string): ChangelogSectionType {
  const lower = title.toLowerCase();
  if (
    lower.includes('added') ||
    lower.includes('añadido') ||
    lower.includes('adicionado') ||
    lower.includes('新增') ||
    lower.includes('追加') ||
    lower.includes('추가')
  ) {
    return 'added';
  }

  if (
    lower.includes('changed') ||
    lower.includes('enhanced') ||
    lower.includes('improved') ||
    lower.includes('cambiado') ||
    lower.includes('modificado') ||
    lower.includes('alterado') ||
    lower.includes('melhorado') ||
    lower.includes('更改') ||
    lower.includes('变更') ||
    lower.includes('変更') ||
    lower.includes('변경')
  ) {
    return 'changed';
  }

  if (
    lower.includes('fixed') ||
    lower.includes('resolved') ||
    lower.includes('corregido') ||
    lower.includes('reparado') ||
    lower.includes('corrigido') ||
    lower.includes('修复') ||
    lower.includes('修正') ||
    lower.includes('수정')
  ) {
    return 'fixed';
  }

  return 'other';
}


/**
 * Parses raw consolidated markdown into structured VersionRelease models
 */
export function parseChangelogMarkdown(markdown: string): VersionRelease[] {
  const lines = markdown.split(/\r?\n/);
  const releases: VersionRelease[] = [];

  let currentRelease: VersionRelease | null = null;
  let currentSection: ChangelogSection | null = null;
  let currentItem: ChangelogItem | null = null;

  const versionHeaderRegex = /^##\s*\[([^\]]+)\](?:\s*-\s*(\d{4}-\d{2}-\d{2}))?/;
  const sectionHeaderRegex = /^###\s+(.+)$/;
  const bulletRegex = /^\s*[-*]\s+(.+)$/;
  const subBulletRegex = /^\s{2,}[-*]\s+(.+)$/;

  for (const rawLine of lines) {
    const trimmed = rawLine.trim();

    // Check for version header: ## [1.7.3] - 2026-10-10
    const versionMatch = rawLine.match(versionHeaderRegex);
    if (versionMatch) {
      if (currentItem && currentSection) {
        currentSection.items.push(currentItem);
        currentItem = null;
      }
      if (currentSection && currentRelease) {
        currentRelease.sections.push(currentSection);
        currentSection = null;
      }
      if (currentRelease) {
        releases.push(currentRelease);
      }

      currentRelease = {
        version: versionMatch[1].trim(),
        date: versionMatch[2] ? versionMatch[2].trim() : '',
        sections: [],
        rawContent: '',
      };
      continue;
    }

    if (!currentRelease) continue;

    // Check for section header: ### Added
    const sectionMatch = rawLine.match(sectionHeaderRegex);
    if (sectionMatch) {
      if (currentItem && currentSection) {
        currentSection.items.push(currentItem);
        currentItem = null;
      }
      if (currentSection) {
        currentRelease.sections.push(currentSection);
      }

      const title = sectionMatch[1].trim();
      currentSection = {
        type: classifySection(title),
        title,
        items: [],
      };
      continue;
    }

    // Check for sub-bullet (nested under previous item): e.g. "  - Live Blueprint CDO..."
    const subMatch = rawLine.match(subBulletRegex);
    if (subMatch && currentItem) {
      if (!currentItem.subitems) {
        currentItem.subitems = [];
      }
      currentItem.subitems.push(subMatch[1].trim());
      continue;
    }

    // Check for standard bullet: - **Feature Name**: Details...
    const bulletMatch = rawLine.match(bulletRegex);
    if (bulletMatch && currentSection) {
      if (currentItem) {
        currentSection.items.push(currentItem);
      }

      const text = bulletMatch[1].trim();
      // Extract optional leading **Title**:
      const titleMatch = text.match(/^\*\*([^*]+)\*\*:\s*(.+)$/);
      if (titleMatch) {
        currentItem = {
          title: titleMatch[1].trim(),
          text: titleMatch[2].trim(),
          raw: text,
        };
      } else {
        currentItem = {
          text,
          raw: text,
        };
      }
      continue;
    }

    // Plain text continuation for current item or section notes
    if (trimmed && currentItem && !trimmed.startsWith('#')) {
      currentItem.text += ' ' + trimmed;
    }
  }

  // Flush remaining buffers
  if (currentItem && currentSection) {
    currentSection.items.push(currentItem);
  }
  if (currentSection && currentRelease) {
    currentRelease.sections.push(currentSection);
  }
  if (currentRelease) {
    releases.push(currentRelease);
  }

  return releases;
}
