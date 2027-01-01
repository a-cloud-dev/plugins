import { mkdirSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { crc32, deflateSync } from 'node:zlib'

const here = dirname(fileURLToPath(import.meta.url))
const into = process.argv[2] ?? here

const chunk = (type, data) => {
  const body = Buffer.concat([Buffer.from(type, 'latin1'), data])
  const size = Buffer.alloc(4)
  const sum = Buffer.alloc(4)
  size.writeUInt32BE(data.length)
  sum.writeUInt32BE(crc32(body))
  return Buffer.concat([size, body, sum])
}

const png = (width, height, colour) => {
  const rows = Buffer.alloc((width * 3 + 1) * height)
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1) {
      rows.set(colour(x / width, y / height), y * (width * 3 + 1) + 1 + x * 3)
    }
  }
  const head = Buffer.alloc(13)
  head.writeUInt32BE(width, 0)
  head.writeUInt32BE(height, 4)
  head.set([8, 2, 0, 0, 0], 8)
  const magic = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10])
  return Buffer.concat([magic, chunk('IHDR', head), chunk('IDAT', deflateSync(rows)), chunk('IEND', Buffer.alloc(0))])
}

const quay = (seed) => (x, y) => {
  const horizon = 0.55
  const ship = Math.abs(x - 0.3 - seed * 0.03) < 0.12 && y > 0.45 && y < 0.6
  const mast = Math.abs(x - 0.3 - seed * 0.03) < 0.006 && y > 0.2 && y < 0.5
  if (ship) return [120, 40, 36]
  if (mast) return [40, 40, 48]
  if (y < horizon) return [150 + 80 * y, 190 + 50 * y, 235]
  const wave = Math.sin(x * 60 + Math.sin(y * 90 + seed) * 3) * 12
  return [30 + wave, 90 + wave, 140 + wave - seed * 2]
}

const write = (path, data) => {
  const target = join(into, path)
  mkdirSync(dirname(target), { recursive: true })
  writeFileSync(target, data)
}

const SENTENCES = [
  'The harbour wakes before the town, and the first boats leave with the tide.',
  'Every pier keeps its own list, which is copied once a day.',
  'We compare both lists and mark each ship that appears only once.',
  'A difference of one ship is common and has a simple reason in most cases.',
  'The keeper of the north pier writes slowly but never forgets a name.',
  'In winter the lists are shorter, and the work is done before noon.',
  'Two people who count the same pier agree more often than one would think.',
  'The sum grows until the evening and falls again after the last bell.',
  'What cannot be counted by day is counted at night with a lamp.',
  'This is the reason why the method holds for small and large harbours alike.',
]
const NAMES = ['Tides', 'Piers', 'Lists', 'Lamps', 'Ropes', 'Keepers', 'Winters', 'Bells', 'Charts', 'Storms']
const SECTIONS = 7

const paragraph = (from) => Array.from({ length: 9 }, (_, step) => SENTENCES[(from * 3 + step * 7) % SENTENCES.length]).join(' ')

const section = (chapter, at) => {
  const key = `${chapter}-${at}`
  const texts = Array.from({ length: 6 }, (_, step) => paragraph(chapter * 11 + at * 5 + step))
  const equation = `\\begin{equation}\\label{eq:${key}}\n  S_{${at}} = \\sum_{i=1}^{${chapter + at}} s_i^{${at}} + \\int_0^1 t^{${chapter}}\\,dt\n\\end{equation}`
  const picture = `\\begin{figure}[ht]\n  \\centering\n  \\includegraphics[width=.7\\linewidth]{quay-${chapter}}\n  \\caption{The quay of chapter ${chapter}}\\label{fig:${key}}\n\\end{figure}`
  const table = `\\begin{table}[ht]\n  \\centering\n  \\begin{tabular}{lrr}\n    \\toprule\n    Pier & Day & Night \\\\\n    \\midrule\n    North & ${chapter * 3} & ${at * 2} \\\\\n    South & ${chapter + at} & ${at} \\\\\n    \\bottomrule\n  \\end{tabular}\n  \\caption{Ships by pier}\\label{tab:${key}}\n\\end{table}`
  const extra = at % 3 === 1 ? picture : at % 3 === 2 ? table : ''
  const cited = `As \\textcite{source${(chapter * 7 + at) % 60}} says, \\cref{eq:${key}} holds.\\footnote{See also \\cref{ch:${(chapter % 10) + 1}}.}`
  return [`\\section{${NAMES[at % 10]} in detail}\\label{sec:${key}}`, texts[0], cited, equation, texts[1], extra, ...texts.slice(2)].join('\n\n')
}

const MAIN = String.raw`\documentclass[12pt,a4paper,oneside]{report}
\usepackage[T1]{fontenc}
\usepackage[english]{babel}
\usepackage{lmodern}
\usepackage{microtype}
\usepackage[margin=30mm]{geometry}
\usepackage{amsmath,amssymb}
\usepackage{graphicx}
\graphicspath{{figures/}}
\usepackage{booktabs}
\usepackage[backend=biber,style=numeric-comp]{biblatex}
\usepackage[hidelinks]{hyperref}
\usepackage{cleveref}
\addbibresource{library.bib}
\title{Harbours in Numbers}
\author{Lea Berg}
\begin{document}
\maketitle
\tableofcontents
\listoffigures
`

const source = (at) => `@article{source${at},\n  author = {${['Berg', 'Nord', 'Hafen', 'Watt'][at % 4]}, ${['Lea', 'Pia', 'Ole'][at % 3]}},\n  title = {${NAMES[at % 10]} and ${NAMES[(at * 3 + 1) % 10]}},\n  journal = {Journal of Harbours},\n  year = {${1960 + at}},\n  volume = {${at + 1}},\n  pages = {${at * 3 + 1}--${at * 3 + 9}},\n}\n`

const thesis = () => {
  const chapters = Array.from({ length: 10 }, (_, at) => at + 1)
  for (const chapter of chapters) {
    const sections = Array.from({ length: SECTIONS }, (_, at) => section(chapter, at + 1))
    write(`thesis/chapters/chapter-${chapter}.tex`, `\\chapter{${NAMES[chapter % 10]}}\\label{ch:${chapter}}\n\n${sections.join('\n\n')}\n`)
    write(`thesis/figures/quay-${chapter}.png`, png(1200, 800, quay(chapter)))
  }
  const included = chapters.map((chapter) => `\\include{chapters/chapter-${chapter}}`).join('\n')
  write('thesis/main.tex', `${MAIN}${included}\n\\printbibliography\n\\end{document}\n`)
  write('thesis/library.bib', Array.from({ length: 60 }, (_, at) => source(at)).join('\n'))
}

write('article/figures/quay.png', png(900, 600, quay(1)))
write('slides/quay.png', png(900, 600, quay(2)))
thesis()
