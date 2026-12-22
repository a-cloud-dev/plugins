import { existsSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import type { Plugin } from 'vite'

const MARKER = 'generated/editor/'
const ROOT = fileURLToPath(new URL('../resources/js/generated/editor/', import.meta.url))
const MISSING = '\0engine-missing:'

const STUB_MODULE = `export default function init() { return Promise.reject(new Error('The editor engine was not built into this bundle')) }
export class Session { static open() { throw new Error('The editor engine was not built into this bundle') } }
export function addFont() { return 0 }`

export function engineStub(): Plugin {
  return {
    name: 'engine-stub',
    enforce: 'pre',
    resolveId(source) {
      const at = source.indexOf(MARKER)
      if (at < 0) return null
      const file = source.slice(at + MARKER.length).split('?')[0] ?? ''
      return existsSync(`${ROOT}${file}`) ? null : `${MISSING}${source}`
    },
    load(id) {
      if (!id.startsWith(MISSING)) return null
      return id.endsWith('?url') ? "export default ''" : STUB_MODULE
    },
  }
}
