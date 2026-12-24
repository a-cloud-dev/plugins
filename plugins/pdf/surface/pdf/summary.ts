import type { Speak } from '../core/words.ts'
import type { Session } from './session.ts'
import { kindOf } from './layers/Annotations.tsx'
import type { Chosen, Comment } from './model.ts'
import { safe, sheetOf } from './report.ts'
import { timeOf } from './sorting.ts'

export type Told = { comment: Comment; answers: readonly Comment[]; heading: string; words?: string }

const INSIDE = 1

export async function withWords(session: Pick<Session, 'ask'>, all: readonly Told[]): Promise<Told[]> {
  const told: Told[] = []
  for (const one of all) {
    const { page, quads } = one.comment
    const [first, last] = [quads[0], quads.at(-1)]
    if (!first || !last) {
      told.push(one)
      continue
    }
    const from = { page, x: first[0] + INSIDE, y: first[1] + first[3] / 2 }
    const to = { page, x: last[0] + last[2] - INSIDE, y: last[1] + last[3] / 2 }
    const chosen = await session.ask<Chosen>({ ask: 'select', from, to, unit: 'letter' })
    told.push({ ...one, words: chosen?.text.replace(/\s+/g, ' ').trim() ?? '' })
  }
  return told
}

export function summaryOf(all: readonly Told[], about: { name: string; at: Date }, say: Speak): string {
  const language = say(['en', 'de'])
  const dated = (at: number | Date) => new Intl.DateTimeFormat(language, { dateStyle: 'medium', timeStyle: 'short' }).format(at)
  const line = ({ author, changed, text }: Comment, more: readonly string[] = []) => {
    const at = timeOf(changed)
    const by = [author ?? say(['No name', 'Ohne Namen']), ...(at === null ? [] : [dated(at)]), ...more].join(' · ')
    return `<p><small>${safe(by)}</small></p>${text?.trim() ? `<p>${safe(text.trim()).replace(/\r\n?|\n/g, '<br>')}</p>` : ''}`
  }
  const row = ({ comment, answers, words }: Told) => {
    const done = comment.state === 'Completed' ? [say(['Done', 'Erledigt'])] : []
    const place = say([`Page ${comment.page + 1}`, `Seite ${comment.page + 1}`])
    const marked = words ? `<blockquote>${safe(words)}</blockquote>` : ''
    const below = answers.length > 0 ? `<ul>${answers.map((answer) => `<li>${line(answer)}</li>`).join('')}</ul>` : ''
    return `<tr><th scope="row" style="width:22%">${place}<br><small>${safe(say(kindOf(comment.kind)))}</small></th><td>${marked}${line(comment, done)}${below}</td></tr>`
  }
  const headings = [...new Set(all.map(({ heading }) => heading))]
  const heads = `<thead><tr><th scope="col" style="width:22%">${say(['Where', 'Wo'])}</th><th scope="col">${say(['Comment', 'Kommentar'])}</th></tr></thead>`
  const content = headings.map((heading) => {
    const own = all.filter((one) => one.heading === heading)
    return `<section><h2>${safe(heading)} (${own.length})</h2><table>${heads}<tbody>${own.map(row).join('')}</tbody></table></section>`
  })
  const count = say([`${all.length} ${all.length === 1 ? 'comment' : 'comments'}, ${dated(about.at)}.`, `${all.length} ${all.length === 1 ? 'Kommentar' : 'Kommentare'}, Stand ${dated(about.at)}.`])
  return sheetOf(language, say([`Comments on ${about.name}`, `Kommentare zu ${about.name}`]), `<p>${safe(count)}</p>${content.join('')}`)
}
