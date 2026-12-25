import { Check, CircleAlert, Eye } from 'lucide-react'
import type { ReactNode } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { useHost } from '../host.ts'
import { RULES, type Judged } from '../rules.ts'

type Props = { all: Judged[]; words: Words; rules?: typeof RULES; way: (judged: Judged) => ReactNode; open: boolean }

const LISTED = 12

function Places({ judged: { places, count } }: { judged: Judged }) {
  const { go } = useHost()
  const say = useWords()
  const pages = [...new Map(places.flatMap((place) => (place.page === null ? [] : [[place.page, { page: place.page, box: place.box }] as const]))).values()]
  if (pages.length === 0) return null
  return (
    <p className="places">
      {pages.slice(0, LISTED).map(({ page, box }) => (
        <button key={page} type="button" className="to-page" onClick={() => go({ page, ...(box ? { box } : {}) })}>
          {say([`Page ${page + 1}`, `Seite ${page + 1}`])}
        </button>
      ))}
      {pages.length > LISTED || count > places.length ? <span>…</span> : null}
    </p>
  )
}

export function Judgements({ all, words, rules = RULES, way, open }: Props) {
  const say = useWords()
  if (all.length === 0) return null
  return (
    <details className="judged" open={open}>
      <summary>{`${say(words)} (${all.length})`}</summary>
      <ul>
        {all.map((judged) => {
          const rule = rules[judged.rule]
          const Icon = judged.status === 'failed' ? CircleAlert : judged.status === 'manual' ? Eye : Check
          return (
            <li key={judged.rule} className={judged.status}>
              <Icon size={16} aria-hidden />
              <div>
                <b>{rule ? say(rule.words) : judged.rule}</b>
                {judged.status === 'passed' || !rule ? null : <small>{say(rule.help)}</small>}
                {judged.status !== 'passed' && judged.rule !== 'figures-alt-text' ? <Places judged={judged} /> : null}
                {judged.status === 'passed' ? null : way(judged)}
              </div>
            </li>
          )
        })}
      </ul>
    </details>
  )
}
