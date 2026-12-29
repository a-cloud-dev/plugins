import type { Glue, Module } from './glue.ts'
import type { Part } from './parts.ts'
import type { Ran, Work } from './program.ts'

const HOME = '/opt/perl-wasm'
const DESK = '/home/web_user/biber'

export type Biber = { glue: Glue; code: WebAssembly.Module; library: Part }

function put(module: Module, path: string, bytes: Uint8Array, canOwn = false): void {
  module.FS.mkdirTree(path.slice(0, path.lastIndexOf('/')))
  module.FS.writeFile(path, bytes, { canOwn })
}

function called(module: Module, args: readonly string[]): number {
  try {
    return module.callMain(args)
  } catch (cause) {
    if (typeof cause === 'object' && cause !== null && 'status' in cause && typeof cause.status === 'number') return cause.status
    throw cause
  }
}

export async function cited({ glue, code, library }: Biber, stem: string, work: Work, folder: string): Promise<Ran> {
  const lines: string[] = []
  const say = (line: string): number => lines.push(line)
  const before = (module: Module): void => {
    for (const [path, bytes] of library) put(module, `${HOME}/${path}`, bytes, true)
    for (const [path, bytes] of work) if (/\.(bib|bcf|ris|xml|conf)$/i.test(path)) put(module, `${DESK}/${path}`, bytes)
    module.FS.chdir(DESK)
  }
  const module = await glue({
    noInitialRun: true,
    thisProgram: `${HOME}/bin/biber`,
    print: say,
    printErr: say,
    preRun: [before],
    instantiateWasm: (imports, done) => {
      void WebAssembly.instantiate(code, imports).then((instance) => done(instance, code))
      return {}
    },
  })
  const end = called(module, [`${HOME}/bin/biber`, '--input-directory', `${DESK}/${folder}`, '--output-file', `${DESK}/${stem}.bbl`, `${DESK}/${stem}.bcf`])
  const files: Work = new Map()
  for (const ending of ['bbl', 'blg']) {
    const name = `${stem}.${ending}`
    if (module.FS.analyzePath(`${DESK}/${name}`).exists) files.set(name, module.FS.readFile(`${DESK}/${name}`))
  }
  return { code: end, said: lines.join('\n'), files }
}
