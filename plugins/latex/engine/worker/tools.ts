import type { Shelves } from './shelves.ts'
import type { Biber } from './biber.ts'
import type { Program } from './program.ts'
import type { Part } from './parts.ts'

export type ProgramName = 'pdftex' | 'xetex' | 'xdvipdfmx' | 'bibtex8' | 'makeindex' | 'synctex'
export type FormatName = 'pdflatex' | 'xelatex'

export type Tools = {
  shelves: Shelves
  program: (name: ProgramName) => Promise<Program>
  base: (format: FormatName) => Promise<Part>
  biber: () => Promise<Biber>
}
