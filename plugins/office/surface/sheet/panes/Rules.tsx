import { ArrowDown, ArrowUp, Trash2 } from 'lucide-react'
import { useEffect, useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Model } from '../model.ts'

type Rule = { priority: number; ranges: readonly string[]; rule: Record<string, Record<string, unknown> | null> | string }

const KINDS: Readonly<Record<string, Words>> = {
  CellIs: ['Value', 'Wert'],
  Expression: ['Formula', 'Formel'],
  Text: ['Text', 'Text'],
  ContainsText: ['Text contains', 'Text enthält'],
  BeginsWith: ['Text begins with', 'Text beginnt mit'],
  EndsWith: ['Text ends with', 'Text endet mit'],
  Duplicate: ['Duplicates', 'Doppelte Werte'],
  Unique: ['Unique values', 'Eindeutige Werte'],
  Top10: ['Top or bottom', 'Obere oder untere'],
  TopN: ['Top or bottom', 'Obere oder untere'],
  AboveAverage: ['Average', 'Durchschnitt'],
  TimePeriod: ['Date', 'Datum'],
  ColorScale: ['Colour scale', 'Farbskala'],
  DataBar: ['Data bars', 'Datenbalken'],
  IconSet: ['Icon set', 'Symbolsatz'],
}
const SIGNS: Readonly<Record<string, string>> = { Greater: '>', Less: '<', GreaterOrEqual: '≥', LessOrEqual: '≤', Equal: '=', NotEqual: '≠', Between: '…', NotBetween: '≠ …' }

const kindOf = ({ rule }: Rule) => (typeof rule === 'string' ? rule : (Object.keys(rule)[0] ?? ''))

function detail({ rule }: Rule): string {
  if (typeof rule === 'string') return ''
  const held = Object.values(rule)[0] ?? {}
  const sign = SIGNS[String(held.op)] ?? ''
  const plain = [held.a, held.b, held.text, held.formula].filter((value) => typeof value === 'string' || typeof value === 'number')
  return [sign, plain.join(' – ')].filter(Boolean).join(' ')
}

function colours({ rule }: Rule): { background?: string; color?: string } {
  const held = typeof rule === 'string' ? {} : (Object.values(rule)[0] ?? {})
  const style = held.style as { fill?: { fg?: { Rgb?: number } }; font?: { color?: { Rgb?: number } } } | undefined
  const hex = (value: number | undefined) => (value === undefined ? undefined : `#${value.toString(16).padStart(6, '0')}`)
  return { background: hex(style?.fill?.fg?.Rgb ?? (held.color as { Rgb?: number } | undefined)?.Rgb), color: hex(style?.font?.color?.Rgb) }
}

export function Rules({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { session, state, readOnly } = model
  const [rules, setRules] = useState<readonly Rule[] | null>(null)
  const { revision, sheet } = state.view
  useEffect(() => void session.ask<{ rules: Rule[] }>('home.manageRules').then((held) => setRules(held?.rules ?? [])), [session, revision, sheet])
  const act = (params: Record<string, number>) => void session.run('home.manageRules', params)
  const tools = (at: number) =>
    [
      { icon: ArrowUp, words: ['Move up', 'Nach oben'] as const, off: at === 0, params: { moveUp: at } },
      { icon: ArrowDown, words: ['Move down', 'Nach unten'] as const, off: at === (rules?.length ?? 0) - 1, params: { moveDown: at } },
      { icon: Trash2, words: ['Delete rule', 'Regel löschen'] as const, off: false, params: { delete: at } },
    ] as const
  return (
    <Pane words={['Rules on this sheet', 'Regeln in diesem Blatt']} onClose={onClose}>
      {rules?.length === 0 ? <p className="soft">{say(['No conditional formatting on this sheet.', 'Keine bedingte Formatierung in diesem Blatt.'])}</p> : null}
      <ul>
        {rules?.map((rule, at) => (
          <li key={at} className="held">
            <button type="button" className="jump" onClick={() => void session.run('selection.set', { range: rule.ranges.join(',') })}>
              <b className="sample" style={colours(rule)}>
                {say(KINDS[kindOf(rule)] ?? ['Rule', 'Regel'])} {detail(rule)}
              </b>
              <span>{rule.ranges.join(', ')}</span>
            </button>
            {readOnly
              ? null
              : tools(at).map(({ icon: Icon, words, off, params }) => (
                  <button key={words[0]} type="button" className="ac-icon-button" aria-label={say(words)} title={say(words)} disabled={off} onClick={() => act(params)}>
                    <Icon size={15} aria-hidden />
                  </button>
                ))}
          </li>
        ))}
      </ul>
    </Pane>
  )
}
