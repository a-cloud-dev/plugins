import { ran, type Work } from './program.ts'
import type { Tools } from './tools.ts'

export type Spot = { page: number; x: number; y: number; width: number; height: number }
export type Line = { path: string; line: number }

const DESK = '/w/'

function valuesOf(said: string): Map<string, string>[] {
  const found: Map<string, string>[] = []
  for (const row of said.split('\n')) {
    const at = row.indexOf(':')
    if (at < 0) continue
    const [name, value] = [row.slice(0, at), row.slice(at + 1)]
    if (name === 'Output') found.push(new Map())
    found.at(-1)?.set(name, value)
  }
  return found
}

export class Places {
  private readonly tools: Tools
  private work: Work = new Map()
  stem = ''

  constructor(tools: Tools) {
    this.tools = tools
  }

  hold(stem: string, synctex: Uint8Array | undefined): void {
    this.stem = stem
    this.work = new Map(synctex ? [[`${stem}.synctex.gz`, synctex], [`${stem}.pdf`, new Uint8Array()]] : [])
  }

  get kept(): Work {
    return this.work
  }

  resume(stem: string, work: Work): void {
    this.stem = stem
    this.work = work
  }

  private async ask(args: readonly string[]): Promise<Map<string, string>[]> {
    if (this.work.size === 0) return []
    const program = await this.tools.program('synctex')
    const { said } = await ran(program, this.tools.shelves, { name: 'synctex', args, work: this.work })
    return valuesOf(said)
  }

  async spots(path: string, line: number): Promise<Spot[]> {
    const found = await this.ask(['view', '-i', `${line}:0:${DESK}./${path}`, '-o', `${this.stem}.pdf`])
    const number = (one: Map<string, string>, name: string): number => Number(one.get(name) ?? 0)
    return found.map((one) => ({ page: number(one, 'Page'), x: number(one, 'h'), y: number(one, 'v'), width: number(one, 'W'), height: number(one, 'H') }))
  }

  async line(page: number, x: number, y: number): Promise<Line | null> {
    const found = await this.ask(['edit', '-o', `${page}:${x}:${y}:${this.stem}.pdf`])
    for (const one of found) {
      const given = one.get('Input')
      const line = Number(one.get('Line'))
      if (!given || !(line > 0)) continue
      const path = given.replace(DESK, '').replace(/^(?:\.\/)+/, '')
      if (!path.startsWith('/')) return { path, line }
    }
    return null
  }
}
