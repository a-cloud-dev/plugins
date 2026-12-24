import type { SurfaceArea } from '@a-cloud/ui/surface'

type OnPaper = { name: string; role: string; lines: [string, string][]; notes: string }

const STYLE = `
  html, body { margin: 0; }
  body { box-sizing: border-box; padding: 24px; background: #fff; color: #111; font: 12px/1.45 Inter, sans-serif; }
  main { columns: 300px; column-gap: 28px; }
  article { break-inside: avoid; margin: 0 0 14px; padding: 0 0 10px; border-bottom: 1px solid #ccc; }
  h2 { margin: 0; font-size: 14px; font-weight: 600; overflow-wrap: anywhere; }
  p { margin: 0; color: #444; overflow-wrap: anywhere; white-space: pre-line; }
  dl { display: grid; grid-template-columns: 84px 1fr; gap: 1px 10px; margin: 4px 0 0; }
  dt { color: #555; overflow-wrap: anywhere; }
  dd { margin: 0; overflow-wrap: anywhere; white-space: pre-line; }
  @page { margin: 14mm; }
  @media print { body { padding: 0; font-size: 9.5pt; } h2 { font-size: 11pt; } }
`

function written(tag: string, text: string): HTMLElement {
  const element = document.createElement(tag)
  element.textContent = text
  return element
}

function drawn(person: OnPaper, notes: string): HTMLElement {
  const article = document.createElement('article')
  article.append(written('h2', person.name))
  if (person.role !== '') article.append(written('p', person.role))
  const pairs: [string, string][] = person.notes === '' ? person.lines : [...person.lines, [notes, person.notes]]
  if (pairs.length > 0) {
    const list = document.createElement('dl')
    for (const [label, value] of pairs) list.append(written('dt', label), written('dd', value))
    article.append(list)
  }
  return article
}

export default function paper(surface: SurfaceArea<{ notes: string }>): void {
  const main = document.createElement('main')
  document.head.append(written('style', STYLE))
  document.body.append(main)
  surface.onMessage(({ type, data }) => {
    if (type === 'people') main.append(...(data as OnPaper[]).map((person) => drawn(person, surface.data.notes)))
    if (type === 'print') surface.print()
  })
}
