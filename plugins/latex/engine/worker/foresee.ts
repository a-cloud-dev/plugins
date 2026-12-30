import type { Work } from './program.ts'
import type { Shelves } from './shelves.ts'

const ASKED = /\\(documentclass|LoadClass|usepackage|RequirePackage|input|usetikzlibrary|usepgfplotslibrary|tcbuselibrary|usetheme|usecolortheme|usefonttheme|useinnertheme|useoutertheme)(?:WithOptions)?\s*(?:\[[^\]]*\])?\s*\{([^{}\\#]+)\}/g
const NAMED: Record<string, (name: string) => string> = {
  documentclass: (name) => `${name}.cls`,
  LoadClass: (name) => `${name}.cls`,
  usetikzlibrary: (name) => `tikzlibrary${name}.code.tex`,
  usepgfplotslibrary: (name) => `tikzlibrarypgfplots.${name}.code.tex`,
  tcbuselibrary: (name) => `tcb${name}.code.tex`,
  usetheme: (name) => `beamertheme${name}.sty`,
  usecolortheme: (name) => `beamercolortheme${name}.sty`,
  usefonttheme: (name) => `beamerfonttheme${name}.sty`,
  useinnertheme: (name) => `beamerinnertheme${name}.sty`,
  useoutertheme: (name) => `beameroutertheme${name}.sty`,
  input: (name) => (/\.\w+$/.test(name) ? name : `${name}.tex`),
}
const READ = /\.(tex|ltx|sty|cls)$/i
const COMMENT = /(?<!\\)%.*/g

export function askedIn(source: string): string[] {
  const found = [...source.replace(COMMENT, '').matchAll(ASKED)]
  return found.flatMap(([, command = '', names = '']) =>
    names.split(',').map((name) => (NAMED[command] ?? ((one) => `${one}.sty`))(name.trim())),
  )
}

export class Foresight {
  private readonly known = new Set<string>()
  private readonly shelves: Shelves
  private readonly load: (shelf: number) => Promise<Uint8Array>
  private readonly coming = new Map<number, Promise<void>>()

  constructor(shelves: Shelves, load: (shelf: number) => Promise<Uint8Array>) {
    this.shelves = shelves
    this.load = load
  }

  async look(project: Work): Promise<void> {
    const texts = [...project].filter(([path]) => READ.test(path)).map(([, bytes]) => new TextDecoder().decode(bytes))
    await this.follow(texts.flatMap(askedIn))
    this.coming.clear()
  }

  private async follow(names: readonly string[]): Promise<void> {
    await Promise.all(names.map((name) => this.one(name)))
  }

  private async one(name: string): Promise<void> {
    if (this.known.has(name)) return
    this.known.add(name)
    const found = this.shelves.find('tex', name)
    if (!found) return
    await this.brought(found.shelf)
    await this.follow(askedIn(new TextDecoder().decode(this.shelves.read(found))))
  }

  private brought(shelf: number): Promise<void> {
    const known = this.coming.get(shelf)
    if (known) return known
    const made = this.load(shelf).then((bytes) => this.shelves.put(shelf, bytes), () => undefined)
    this.coming.set(shelf, made)
    return made
  }
}
