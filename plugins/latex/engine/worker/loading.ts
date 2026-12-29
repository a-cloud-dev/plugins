import { decompress } from 'fzstd'
import pdftex from '../built/programs/pdftex.mjs'
import xetex from '../built/programs/xetex.mjs'
import xdvipdfmx from '../built/programs/xdvipdfmx.mjs'
import bibtex8 from '../built/programs/bibtex8.mjs'
import makeindex from '../built/programs/makeindex.mjs'
import synctex from '../built/programs/synctex.mjs'
import biber from '../built/programs/biber.mjs'
import type { Glue } from './glue.ts'
import { lending } from './memory.ts'
import { partOf, type Part } from './parts.ts'
import type { Program } from './program.ts'
import { Shelves, type Index } from './shelves.ts'
import type { FormatName, ProgramName, Tools } from './tools.ts'

const GLUES: Record<ProgramName, Glue> = { pdftex, xetex, xdvipdfmx, bibtex8, makeindex, synctex }

export const UNLOADED = 'unloaded'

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

function shelf(url: string): Uint8Array {
  const asked = new XMLHttpRequest()
  asked.open('GET', url, false)
  asked.responseType = 'arraybuffer'
  try {
    asked.send()
  } catch {
    throw new Error(UNLOADED)
  }
  const { response } = asked
  if (asked.status !== 200 || !(response instanceof ArrayBuffer)) throw new Error(UNLOADED)
  return decompress(new Uint8Array(response))
}

export async function toolsFrom(address: string): Promise<Tools> {
  const place = (name: string): string => new URL(`tex/${name}`, address).href
  const fetched = async (name: string): Promise<Response> => {
    const answer = await fetch(place(name)).catch(() => null)
    if (!answer?.ok) throw new Error(UNLOADED)
    return answer
  }
  const opened = async (name: string): Promise<Uint8Array> => decompress(new Uint8Array(await (await fetched(name)).arrayBuffer()))
  const index: Index = JSON.parse(new TextDecoder().decode(await opened('index.bin')))
  const code = once(async (name) => WebAssembly.compile(new Uint8Array(await opened(`${name}.bin`)).buffer))
  const memory = lending()
  const part = once(async (name) => partOf(await opened(`${name}.bin`)))
  const base = once(async (name): Promise<Part> => new Map([...(await part('base')), ...(await part(name))]))
  return {
    shelves: new Shelves(index, (at) => shelf(place(`${at}.bin`))),
    program: async (name): Promise<Program> => ({ glue: GLUES[name], code: await code(name), memory }),
    base: (format: FormatName) => base(format),
    biber: async () => ({ glue: biber, code: await code('biber'), library: await part('perl') }),
  }
}
