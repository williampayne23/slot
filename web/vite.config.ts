import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import tailwindcss from '@tailwindcss/vite'
import { resolve } from 'path'
import { rmSync } from 'fs'

// VITE_STANDALONE=1 builds the Make page on its own, for any web server: games are kept in the
// browser, and every address is relative so the site can sit in a folder.
const alone = process.env.VITE_STANDALONE === '1'

/** The standalone page's name, and none of the files that only a handheld's pages use. */
const standalone = {
  name: 'slot-standalone',
  transformIndexHtml: (html: string) => html.replace(/<title>.*<\/title>/, '<title>Make a game</title>'),
  closeBundle() {
    for (const only of ['bootlogo.bmp', 'platforms']) rmSync(resolve(__dirname, 'dist-static', only), { recursive: true, force: true })
  },
}

export default defineConfig({
  plugins: [vue(), tailwindcss(), ...(alone ? [standalone] : [])],
  base: alone ? './' : '/',
  build: alone ? { outDir: 'dist-static' } : {},
  resolve: {
    alias: {
      '@': resolve(__dirname, 'src'),
    },
  },
  server: {
    proxy: {
      '/api': process.env.SLOT_URL ?? 'http://192.168.0.2',
    },
  },
})
