import { decompress } from 'fzstd'
import pdftex from '../built/programs/pdftex.mjs'
import xetex from '../built/programs/xetex.mjs'
import xdvipdfmx from '../built/programs/xdvipdfmx.mjs'
import bibtex8 from '../built/programs/bibtex8.mjs'
import makeindex from '../built/programs/makeindex.mjs'
import synctex from '../built/programs/synctex.mjs'
import biberGlue from '../built/programs/biber.mjs'
import type { Biber } from './biber.ts'
import { Foresight } from './foresee.ts'
import type { Glue } from './glue.ts'
import { Loader, type Marks } from './loader.ts'
import { lending } from './memory.ts'
import { partOf, type Part } from './parts.ts'
import type { Program } from './program.ts'
import { Shelves, type Index } from './shelves.ts'
import type { FormatName, ProgramName, Tools } from './tools.ts'

const GLUES: Record<ProgramName, Glue> = { pdftex, xetex, xdvipdfmx, bibtex8, makeindex, synctex }

function once<T>(make: (name: string) => Promise<T>): (name: string) => Promise<T> {
  const held = new Map<string, Promise<T>>()
  return (name) => {
    const found = held.get(name)
    if (found) return found
    const made = make(name)
    held.set(name, made)
    made.catch(() => held.delete(name))
    return made
  }
}

type Listed = { shelves: Index; files: Marks }

export async function toolsFrom(address: string): Promise<{ tools: Tools; loader: Loader }> {
  const loader = new Loader((name) => new URL(`tex/${name}.bin`, address).href)
  const opened = async (name: string): Promise<Uint8Array> => decompress(await loader.get(name))
  const { shelves: index, files }: Listed = JSON.parse(new TextDecoder().decode(await opened('index')))
  loader.knows(files)
  const code = once(async (name) => WebAssembly.compile(new Uint8Array(await opened(name)).buffer))
  const memory = lending()
  const part = once(async (name) => partOf(await opened(name)))
  const base = once(async (name): Promise<Part> => {
    const [first, second] = await Promise.all([part('base'), part(name)])
    return new Map([...first, ...second])
  })
  const shelves = new Shelves(index, (at) => decompress(loader.now(String(at))))
  const foresight = new Foresight(shelves, (at) => opened(String(at)))
  const biber = async (): Promise<Biber> => {
    const [compiled, library] = await Promise.all([code('biber'), part('perl')])
    return { glue: biberGlue, code: compiled, library }
  }
  const tools: Tools = {
    shelves,
    program: async (name): Promise<Program> => ({ glue: GLUES[name], code: await code(name), memory }),
    base: (format: FormatName) => base(format),
    biber,
    async ready(format, project) {
      await Promise.all([foresight.look(project), code(format === 'xelatex' ? 'xetex' : 'pdftex'), base(format)])
    },
  }
  return { tools, loader }
}
