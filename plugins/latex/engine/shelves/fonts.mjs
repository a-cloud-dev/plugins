import { execFileSync } from 'node:child_process'

const TELL = '%{index}\t%{weight}\t%{width}\t%{slant}\t%{file}\t%{[]family{%{family}|}}\t%{[]style{%{style}|}}\t%{[]fullname{%{fullname}|}}\n'

const rounded = (value) => String(Math.round(Number.parseFloat(value) || 0))

export function fontList(files) {
  const fonts = files.filter(({ kind }) => kind === 'opentype' || kind === 'truetype')
  const places = new Map(fonts.map(({ file, kind, name }) => [file, `/t/${kind}/${name}`]))
  const told = execFileSync('fc-scan', ['--format', TELL, ...places.keys()], { encoding: 'utf8' })
  const lines = told.split('\n').filter((line) => line !== '')
  const one = (line) => {
    const [index, weight, width, slant, file, ...names] = line.split('\t')
    const numbers = [index, weight, width, slant].map(rounded)
    return [...numbers, places.get(file), ...names.map((name) => name.replace(/\|$/, ''))].join('\t')
  }
  return `${lines.map(one).sort().join('\n')}\n`
}
