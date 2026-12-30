import type { Text } from './writing.ts'

const BABEL = new Map(Object.entries({ de: 'ngerman', 'de-at': 'naustrian', 'de-ch': 'nswissgerman', en: 'english', 'en-gb': 'british', 'en-us': 'american', fr: 'french', es: 'spanish', it: 'italian', nl: 'dutch', pt: 'portuguese', 'pt-br': 'brazilian', pl: 'polish', sv: 'swedish', da: 'danish', cs: 'czech' }))
const FIRST = ['amsmath', 'amssymb', 'graphicx', 'longtable']

export function wholeWords({ title, author, date, body, needs }: Text, language: string): string {
  const code = language.toLowerCase()
  const name = BABEL.get(code) ?? (/^[a-z]{2}(?:-[a-z]+)*$/.test(code) ? BABEL.get(code.slice(0, 2)) : undefined)
  const used = (wanted: string) => (needs.includes(wanted) ? [wanted === 'ulem' ? '\\usepackage[normalem]{ulem}' : `\\usepackage{${wanted}}`] : [])
  const head = title || author ? [`\\title{${title}}`, `\\author{${author}}`, `\\date{${date}}`, ''] : []
  return [
    '\\documentclass{article}',
    '\\usepackage[T1]{fontenc}',
    '\\usepackage{lmodern}',
    ...(name ? [`\\usepackage[${name}]{babel}`] : []),
    ...[...FIRST, 'ulem', 'hyperref'].flatMap(used),
    '',
    ...head,
    '\\begin{document}',
    ...(head.length > 0 ? ['\\maketitle', ''] : ['']),
    body.trimEnd(),
    '',
    '\\end{document}',
    '',
  ].join('\n')
}
