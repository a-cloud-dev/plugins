import type { ProjectSource } from '@acloud/plugin-sdk'
import type { CompileOutcome } from './compile'

export type ServerEngine = 'pdflatex' | 'xelatex' | 'lualatex'
export type Compiler = 'browser' | ServerEngine

type ServerResult = {
  ok: boolean
  log: string
  pdfBase64: string | null
  cached: boolean
  durationMs: number
}

export function compileOnServer(
  call: <T>(action: string, payload: unknown) => Promise<T>,
  engine: ServerEngine,
  files: ProjectSource[],
  mainFile: string,
) {
  let cancel: () => void = () => undefined
  const cancelled = new Promise<never>((_, reject) => {
    cancel = () => reject(new Error('Compilation cancelled'))
  })
  const response = call<ServerResult>('tex:compile', {
    engine, mainFile, files: files.map(({ path, text }) => ({ path, text })),
  }).then((result): CompileOutcome & { cached: boolean } => {
    if (!result || typeof result.ok !== 'boolean' || typeof result.log !== 'string'
      || typeof result.cached !== 'boolean' || !Number.isFinite(result.durationMs)
      || (result.pdfBase64 !== null && typeof result.pdfBase64 !== 'string')) {
      throw new Error('Invalid server compiler response')
    }
    const pdf = result.pdfBase64 === null ? null : Uint8Array.from(atob(result.pdfBase64), char => char.charCodeAt(0))
    if (result.ok && !pdf?.length) throw new Error('Server compiler returned no PDF')
    return { pdf, log: result.log, ok: result.ok, durationMs: result.durationMs, cached: result.cached }
  })
  return { result: Promise.race([response, cancelled]), cancel: () => cancel() }
}
