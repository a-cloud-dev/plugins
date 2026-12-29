import type { Files, Glue, Module } from './glue.ts'
import { isShort, SHORT } from './memory.ts'
import type { Shelves } from './shelves.ts'
import { settingsOf } from './settings.ts'
import { mounted, type Extra } from './tree.ts'

export type Program = { glue: Glue; code: WebAssembly.Module; memory: () => WebAssembly.Memory }
export type Work = Map<string, Uint8Array>
export type Ran = { code: number; said: string; files: Work }
export type Job = { name: string; args: readonly string[]; work: Work; folder?: string; extra?: Extra; room?: number; env?: Record<string, string> }

const ROOT = '/t'
const DESK = '/w'

function placed(files: Files, { work, name, folder = '' }: Job): void {
  files.mkdirTree('/bin')
  files.writeFile(`/bin/${name}`, new Uint8Array())
  files.mkdirTree(DESK)
  for (const [path, bytes] of work) {
    const cut = path.lastIndexOf('/')
    if (cut > 0) files.mkdirTree(`${DESK}/${path.slice(0, cut)}`)
    files.writeFile(`${DESK}/${path}`, bytes, { canOwn: true })
  }
  files.mkdirTree(`${DESK}/${folder}`)
  files.chdir(`${DESK}/${folder}`)
}

function gathered(files: Files, folder: string, into: Work): void {
  for (const name of files.readdir(`${DESK}/${folder}`)) {
    if (name === '.' || name === '..') continue
    const path = `${folder}${name}`
    if (files.isDir(files.stat(`${DESK}/${path}`).mode)) gathered(files, `${path}/`, into)
    else into.set(path, files.readFile(`${DESK}/${path}`))
  }
}

export async function ran({ glue, code, memory }: Program, shelves: Shelves, job: Job): Promise<Ran> {
  const lines: string[] = []
  const say = (line: string): number => lines.push(line)
  const settings = new TextEncoder().encode(settingsOf(ROOT, job.room ?? 0, job.folder ? `:${DESK}` : ''))
  const extra = new Map(job.extra)
  extra.set('cnf/texmf.cnf', settings)
  const before = (module: Module): void => {
    Object.assign(module.ENV, { TEXMFCNF: `${ROOT}/cnf`, ...job.env })
    mounted(module.FS, shelves, extra, ROOT)
    placed(module.FS, job)
  }
  const module = await glue({
    noInitialRun: true,
    wasmMemory: memory(),
    thisProgram: `/bin/${job.name}`,
    print: say,
    printErr: say,
    preRun: [before],
    instantiateWasm: (imports, done) => {
      void WebAssembly.instantiate(code, imports).then((instance) => done(instance, code))
      return {}
    },
  })
  let end = 0
  try {
    end = module.callMain(job.args)
  } catch (cause) {
    say(String(cause))
    end = -1
  }
  if (end !== 0 && lines.some(isShort)) throw new Error(SHORT)
  const files: Work = new Map()
  gathered(module.FS, '', files)
  return { code: end, said: lines.join('\n'), files }
}
