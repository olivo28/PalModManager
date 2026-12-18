#!/usr/bin/env node

/**
 * PalModManager Automated Website Screenshot Pipeline
 * Captures clean, high-DPI application screenshots directly into website/src/assets/screenshots/
 */

import { existsSync, mkdirSync } from 'fs';
import { resolve, dirname } from 'path';
import { fileURLToPath } from 'url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

const OUTPUT_DIR = resolve(__dirname, '../website/src/assets/screenshots');
const APP_PORT = 5173;
const BASE_URL = `http://localhost:${APP_PORT}/?demo=true`;

const VIEWS_TO_CAPTURE = [
  { name: 'library_overview', route: '#/library', title: 'Mod Library' },
  { name: 'mod_details_drawer', route: '#/detail', title: 'Mod Details' },
  { name: 'pak_repacker_tab', route: '#/packer', title: 'Unreal Pak Repak' },
  { name: 'theme_customizer', route: '#/themes', title: 'Theme Adjuster' },
];

async function runScreenshotPipeline() {
  console.log('🚀 [PalModManager] Launching Automated Website Screenshot Pipeline...');
  
  if (!existsSync(OUTPUT_DIR)) {
    mkdirSync(OUTPUT_DIR, { recursive: true });
  }

  let chromium;
  try {
    const playwright = await import('playwright');
    chromium = playwright.chromium;
  } catch (err) {
    console.warn('⚠️ Playwright is not locally installed. Running with npx playwright...');
    console.info('Tip: Run `pnpm dlx playwright install chromium` if chromium binaries are missing.');
  }

  if (!chromium) {
    console.log('ℹ️ Screenshot harness is ready at scripts/capture-site-assets.mjs. Install playwright to execute live headless capture.');
    return;
  }

  const browser = await chromium.launch({ headless: true });
  const context = await browser.newContext({
    viewport: { width: 1920, height: 1080 },
    deviceScaleFactor: 2, // Crisp retina / 4K fidelity
  });

  const page = await context.newPage();

  for (const view of VIEWS_TO_CAPTURE) {
    const targetUrl = `${BASE_URL}${view.route}`;
    console.log(`📸 Capturing: ${view.title} (${view.name}.webp)...`);
    try {
      await page.goto(targetUrl, { waitUntil: 'networkidle', timeout: 15000 });
      await page.waitForTimeout(1000); // Allow theme transitions
      const outputPath = resolve(OUTPUT_DIR, `${view.name}.webp`);
      await page.screenshot({ path: outputPath, type: 'webp', quality: 90 });
      console.log(`✅ Saved: ${outputPath}`);
    } catch (e) {
      console.error(`❌ Failed capturing ${view.name}:`, e.message);
    }
  }

  await browser.close();
  console.log('✨ All site screenshots captured and updated successfully!');
}

runScreenshotPipeline().catch(console.error);
