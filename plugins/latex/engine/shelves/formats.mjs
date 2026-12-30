import { readFileSync } from 'node:fs'
import { gunzipSync } from 'node:zlib'
import { lending } from '../worker/memory.ts'
import { ran } from '../worker/program.ts'

const PROGRAMS = {
  pdflatex: { program: 'pdftex', args: ['-ini', '-interaction=nonstopmode', '-jobname=pdflatex', '-progname=pdflatex', '-translate-file=cp227.tcx', '*pdflatex.ini'] },
  xelatex: { program: 'xetex', args: ['-ini', '-interaction=nonstopmode', '-jobname=xelatex', '-progname=xelatex', '-etex', 'xelatex.ini'] },
}

const FIXED = { SOURCE_DATE_EPOCH: '1772323200', FORCE_SOURCE_DATE: '1' }

export async function programOf(folder, name) {
  const { default: glue } = await import(`${folder}/${name}.mjs`)
  return { glue, code: await WebAssembly.compile(readFileSync(`${folder}/${name}.wasm`)), memory: lending() }
}

export async function format({ name, programs, shelves, extra }) {
  const { program, args } = PROGRAMS[name]
  const made = await ran(await programOf(programs, program), shelves, { name, args, work: new Map(), extra, env: FIXED })
  const file = made.files.get(`${name}.fmt`)
  if (made.code !== 0 || !file) throw new Error(`${name} was not dumped (${made.code}):\n${made.said}`)
  return gunzipSync(file)
}
