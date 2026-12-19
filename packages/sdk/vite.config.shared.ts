import tailwindcss from '@tailwindcss/vite'
import path from 'node:path'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'
import { viteSingleFile } from 'vite-plugin-singlefile'

export function createPluginViteConfig(pluginWebDir: string, outFileName: string) {
  const repoRoot = path.resolve(pluginWebDir, '..', '..', '..')
  const outDir = path.resolve(pluginWebDir, '..', 'assets')
  return defineConfig({
    root: pluginWebDir,
    plugins: [react(), tailwindcss(), viteSingleFile()],
    resolve: {
      alias: {
        '@acloud/plugin-sdk': path.resolve(repoRoot, 'packages/sdk/src'),
      },
    },
    build: {
      outDir,
      emptyOutDir: false,
      assetsInlineLimit: 100_000_000,
      cssCodeSplit: false,
      minify: 'esbuild',
      rollupOptions: {
        input: path.resolve(pluginWebDir, outFileName),
      },
    },
  })
}
