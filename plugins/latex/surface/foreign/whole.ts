import type { Text } from './writing.ts'

const BABEL: Record<string, string> = { de: 'ngerman', 'de-at': 'naustrian', 'de-ch': 'nswissgerman', en: 'english', 'en-gb': 'british', 'en-us': 'american', fr: 'french', es: 'spanish', it: 'italian', nl: 'dutch', pt: 'portuguese', 'pt-br': 'brazilian', pl: 'polish', sv: 'swedish', da: 'danish', cs: 'czech' }
const FIRST = ['amsmath', 'amssymb', 'graphicx', 'longtable']

export function wholeWords({ title, author, date, body, needs }: Text, language: string): string {
  const code = language.toLowerCase()
  const name = BABEL[code] ?? BABEL[code.slice(0, 2)]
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
