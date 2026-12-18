import { describe, it, expect } from 'vitest';
import {
  escapeHtml,
  formatInlineMarkdown,
  parseChangelogMarkdown,
} from '../../src/ui/modals/changelog/parser';
import {
  parseModFilename,
  compareVersions,
} from '../../src/ui/mods/library/helpers';
import { descriptionToHtml } from '../../src/utils/bbcode';

describe('Changelog markdown parser (6 languages & XSS)', () => {
  it('parses releases, multilingual section headers, and nested sub-bullets', () => {
    const md = [
      '## [1.7.4] - 2026-12-04',
      '### Added',
      '- Main feature',
      '  - Sub-detail A',
      '### Modificado',
      '- Cambio en español',
      '### 修复',
      '- 简体中文修复',
    ].join('\n');

    const releases = parseChangelogMarkdown(md);
    expect(releases).toHaveLength(1);
    expect(releases[0].version).toBe('1.7.4');
    expect(releases[0].date).toBe('2026-12-04');
    expect(releases[0].sections.map((s) => s.type)).toEqual(['added', 'changed', 'fixed']);
    expect(releases[0].sections[0].items[0].subitems).toEqual(['Sub-detail A']);
  });

  it('escapes raw HTML in inline markdown', () => {
    expect(escapeHtml('<script>alert(1)</script>')).toBe('&lt;script&gt;alert(1)&lt;/script&gt;');
    const formatted = formatInlineMarkdown('**Bold** `<img onerror=x>` [Docs](https://example.com)');
    expect(formatted).toContain('<strong class="changelog-bold">Bold</strong>');
    expect(formatted).toContain('&lt;img onerror=x&gt;');
    expect(formatted).toContain('href="https://example.com"');
  });
});

describe('Library filename & SemVer helpers', () => {
  it('extracts mod name, Nexus ID, and version while ignoring release years', () => {
    const parsed = parseModFilename('Pal_Work_Priority 5376 0.5 1730000000.zip');
    expect(parsed.nexusId).toBe(5376);
    expect(parsed.name).toBe('Pal Work Priority');
    expect(parsed.version).toBe('0.5');

    const withYear = parseModFilename('CoolMod 2025 1234 v1.2.zip');
    expect(withYear.nexusId).toBe(1234);
    expect(withYear.version).toBe('v1.2');
  });

  it('compares multi-segment versions numerically', () => {
    expect(compareVersions('1.10.0', '1.2.0')).toBeGreaterThan(0);
    expect(compareVersions('1.7.4', '1.7.4')).toBe(0);
    expect(compareVersions('1.7.3', '1.7.4')).toBeLessThan(0);
  });
});

describe('BBCode & Markdown description converter', () => {
  it('renders BBCode headings, lists, and spoilers cleanly', () => {
    const html = descriptionToHtml('[heading]Install[/heading][list][*]Step 1[*]Step 2[/list][spoiler=Notes]Hidden[/spoiler]');
    expect(html).toContain('<h3 class="bbcode-heading">Install</h3>');
    expect(html).toContain('<li>Step 1</li><li>Step 2</li>');
    expect(html).toContain('<summary>Spoiler: Notes</summary>');
  });

  it('strips dangerous script tags during sanitization', () => {
    const html = descriptionToHtml('Safe text<script>evil()</script>');
    expect(html).toContain('Safe text');
    expect(html).not.toContain('<script>');
  });
});
