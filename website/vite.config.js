import { defineConfig } from 'vite';
import { fileURLToPath } from 'url';
import { dirname, resolve } from 'path';

const __dirname = dirname(fileURLToPath(import.meta.url));
const CLEAN_ROUTES = new Set(['/mods', '/tools', '/themes', '/guides', '/changelog', '/specs', '/legal']);

function cleanUrlsPlugin() {
  const rewrite = (req, _res, next) => {
    if (!req.url) return next();
    const [rawPath, query] = req.url.split('?');
    const normalized = rawPath.length > 1 && rawPath.endsWith('/') ? rawPath.slice(0, -1) : rawPath;
    if (CLEAN_ROUTES.has(normalized)) {
      req.url = `${normalized}.html${query ? `?${query}` : ''}`;
    }
    next();
  };
  return {
    name: 'pmm-clean-urls',
    configureServer(server) {
      server.middlewares.use(rewrite);
    },
    configurePreviewServer(server) {
      server.middlewares.use(rewrite);
    },
  };
}

export default defineConfig({
  base: process.env.GITHUB_PAGES === 'true' ? '/PalModManager/' : './',
  publicDir: resolve(__dirname, 'public'),
  plugins: [cleanUrlsPlugin()],
  build: {
    outDir: 'dist',
    rollupOptions: {
      input: {
        main: resolve(__dirname, 'index.html'),
        mods: resolve(__dirname, 'mods.html'),
        tools: resolve(__dirname, 'tools.html'),
        themes: resolve(__dirname, 'themes.html'),
        guides: resolve(__dirname, 'guides.html'),
        changelog: resolve(__dirname, 'changelog.html'),
        specs: resolve(__dirname, 'specs.html'),
        legal: resolve(__dirname, 'legal.html'),
        notFound: resolve(__dirname, '404.html'),
      },
    },
  },
  server: {
    port: 3000,
    open: true,
    fs: {
      allow: ['..'],
    },
  },
});
