import en from '../locales/en.json';
import es from '../locales/es.json';
import pt from '../locales/pt.json';
import zhCN from '../locales/zh-CN.json';
import ja from '../locales/ja.json';
import ko from '../locales/ko.json';

export type SupportedLocale = 'en' | 'es' | 'pt' | 'zh-CN' | 'ja' | 'ko';

const dictionaries: Record<SupportedLocale, Record<string, any>> = {
  en,
  es,
  pt,
  'zh-CN': zhCN,
  ja,
  ko,
};

let currentLocale: SupportedLocale = 'en';

export function getCurrentLocale(): SupportedLocale {
  return currentLocale;
}

export function getInitialLocale(): SupportedLocale {
  const saved = localStorage.getItem('pmm_website_locale');
  if (saved && saved in dictionaries) return saved as SupportedLocale;
  const browserLang = navigator.language || '';
  if (browserLang.startsWith('es')) return 'es';
  if (browserLang.startsWith('pt')) return 'pt';
  if (browserLang.startsWith('zh')) return 'zh-CN';
  if (browserLang.startsWith('ja')) return 'ja';
  if (browserLang.startsWith('ko')) return 'ko';
  return 'en';
}

export function t(keyPath: string): string {
  const dict = dictionaries[currentLocale] || dictionaries.en;
  const keys = keyPath.split('.');
  let val: any = dict;
  for (const k of keys) {
    if (val && typeof val === 'object' && k in val) {
      val = val[k];
    } else {
      let fallback: any = dictionaries.en;
      for (const fk of keys) {
        if (fallback && typeof fallback === 'object' && fk in fallback) {
          fallback = fallback[fk];
        } else {
          return keyPath;
        }
      }
      return typeof fallback === 'string' ? fallback : keyPath;
    }
  }
  return typeof val === 'string' ? val : keyPath;
}

export function applyTranslations(root: ParentNode = document): void {
  if (root === document) {
    document.documentElement.lang = currentLocale;
    document.querySelectorAll<HTMLSelectElement>('.lang-select').forEach((sel) => {
      sel.value = currentLocale;
    });
  }
  root.querySelectorAll<HTMLElement>('[data-i18n]').forEach((el) => {
    const key = el.getAttribute('data-i18n');
    if (key) el.textContent = t(key);
  });
  root.querySelectorAll<HTMLElement>('[data-i18n-title]').forEach((el) => {
    const key = el.getAttribute('data-i18n-title');
    if (key) el.setAttribute('title', t(key));
  });
  root.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>('[data-i18n-placeholder]').forEach((el) => {
    const key = el.getAttribute('data-i18n-placeholder');
    if (key) el.placeholder = t(key);
  });
}

export function setLanguage(lang: SupportedLocale): void {
  if (!(lang in dictionaries)) return;
  currentLocale = lang;
  localStorage.setItem('pmm_website_locale', lang);
  applyTranslations();
  window.dispatchEvent(new CustomEvent('pmm:locale-changed', { detail: lang }));
}

export function initI18n(): void {
  currentLocale = getInitialLocale();
  applyTranslations();
  document.querySelectorAll<HTMLSelectElement>('.lang-select').forEach((sel) => {
    sel.addEventListener('change', (e) => {
      setLanguage((e.target as HTMLSelectElement).value as SupportedLocale);
    });
  });
}
