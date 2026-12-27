import type { Words } from '../core/words.ts'
import { RULES, type Judged } from './rules.ts'

type Say = (words: Words) => string
type About = { name: string; pages: number; at: Date }

const LISTED = 200

const PARTS: readonly { status: Judged['status']; words: Words; none: Words }[] = [
  { status: 'failed', words: ['To mend', 'Zu beheben'], none: ['Nothing a program can find.', 'Nichts, was ein Programm finden kann.'] },
  { status: 'manual', words: ['For a person to judge', 'Von einem Menschen zu beurteilen'], none: ['Nothing.', 'Nichts.'] },
  { status: 'passed', words: ['Fine', 'In Ordnung'], none: ['Nothing.', 'Nichts.'] },
  { status: 'skipped', words: ['Not checked', 'Nicht geprüft'], none: ['Nothing.', 'Nichts.'] },
]

const STYLE =
  'body{font:1rem/1.5 system-ui,sans-serif;max-width:46rem;margin:2rem auto;padding:0 1rem;color:#1c1f26;background:#fff}h1{font-size:1.5rem;line-height:1.25;overflow-wrap:anywhere}h2{font-size:1.15rem;margin-top:2rem}table{border-collapse:collapse;width:100%}th,td{text-align:left;vertical-align:top;padding:.5rem .75rem .5rem 0;border-bottom:1px solid #d5d8de}th{width:40%}p{margin:.25rem 0}td p{margin:0}blockquote{margin:0 0 .25rem;padding:0 .75rem;border-left:3px solid #d5d8de;font-style:italic}ul{margin:.5rem 0 0;padding-left:1.25rem}small{color:#5b6270}tr{break-inside:avoid}'

export const safe = (text: string): string => text.replace(/[&<>"]/g, (sign) => `&#${sign.charCodeAt(0)};`)

export function sheetOf(language: string, title: string, content: string): string {
  return `<!doctype html><html lang="${language}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>${safe(title)}</title><style>${STYLE}</style></head><body><main><h1>${safe(title)}</h1>${content}</main></body></html>`
}

export function pagesOf({ places, count }: Judged, say: Say): string {
  const pages = [...new Set(places.flatMap(({ page }) => (page === null ? [] : [page + 1])))].sort((a, b) => a - b)
  if (pages.length === 0) return ''
  const more = pages.length > LISTED || count > places.length ? ' …' : ''
  const named = pages.slice(0, LISTED).join(', ')
  return pages.length === 1 ? say([`Page ${named}${more}`, `Seite ${named}${more}`]) : say([`Pages ${named}${more}`, `Seiten ${named}${more}`])
}

function row(judged: Judged, say: Say): string {
  const rule = RULES[judged.rule]
  const name = rule ? say(rule.words) : judged.rule
  const help = rule && judged.status !== 'passed' ? `<p>${safe(say(rule.help))}</p>` : ''
  const pages = judged.status === 'failed' ? pagesOf(judged, say) : ''
  return `<tr><th scope="row">${safe(name)}</th><td>${help}${pages ? `<p>${safe(pages)}</p>` : ''}</td></tr>`
}

export function reportOf(rules: readonly Judged[], { name, pages, at }: About, say: Say): string {
  const language = say(['en', 'de'])
  const title = say([`Accessibility of ${name}`, `Barrierefreiheit von ${name}`])
  const day = at.toLocaleString(language, { dateStyle: 'long', timeStyle: 'short' })
  const heads = `<thead><tr><th scope="col">${say(['Point', 'Punkt'])}</th><th scope="col">${say(['What to know', 'Was zu wissen ist'])}</th></tr></thead>`
  const parts = PARTS.flatMap(({ status, words, none }) => {
    const own = rules.filter((rule) => rule.status === status)
    if (status === 'skipped' && own.length === 0) return []
    const held = own.length > 0 ? `<table>${heads}<tbody>${own.map((rule) => row(rule, say)).join('')}</tbody></table>` : `<p>${say(none)}</p>`
    return [`<section><h2>${say(words)} (${own.length})</h2>${held}</section>`]
  })
  const about = say([`Checked on ${day}, ${pages} ${pages === 1 ? 'page' : 'pages'}, ${rules.length} points.`, `Geprüft am ${day}, ${pages} ${pages === 1 ? 'Seite' : 'Seiten'}, ${rules.length} Punkte.`])
  const limit = say(['A program finds only a part of what matters. The points for a person are open until someone has looked.', 'Ein Programm findet nur einen Teil. Die Punkte für einen Menschen sind offen, bis jemand nachgesehen hat.'])
  return sheetOf(language, title, `<p>${safe(about)}</p><p>${limit}</p>${parts.join('')}`)
}
