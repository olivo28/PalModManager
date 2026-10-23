export type ChangelogSectionType = 'added' | 'changed' | 'fixed' | 'other';

export interface ChangelogItem {
  title?: string;
  text: string;
  raw: string;
  subitems?: string[];
}

export interface ChangelogSection {
  type: ChangelogSectionType;
  title: string;
  items: ChangelogItem[];
}

export interface VersionRelease {
  version: string;
  date: string;
  sections: ChangelogSection[];
  rawContent: string;
}

export type ChangelogFilterCategory = 'all' | 'added' | 'changed' | 'fixed';
