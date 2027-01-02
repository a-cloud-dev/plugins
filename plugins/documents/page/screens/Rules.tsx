import { NavItem, NavSection, useFormat, useState, useT } from '@a-cloud/ui'
import type { Shelf, Workflow } from '../generated.ts'
import { Rule } from './Rule.tsx'
import { BLANK, draftOf, type Draft, hasCondition } from './draft.ts'
import { useOwn } from './own.ts'
import { nameOf } from './said.ts'
import type { Asking, Entry } from './Side.tsx'
import type { Browsing } from './useShelf.ts'
import { trialText } from './trials.ts'
import { NOTHING } from './wanted.ts'

type Given = { shelf: Shelf; browsing: Browsing; entry: Entry; onAsk: (asking: Asking) => void }

function useRuleName({ senders, kinds, tags, folders, fields }: Shelf) {
  const t = useT()
  const { fill } = useFormat()
  const { shown } = useOwn()
  const fieldOf = (id: number | null) => fields.find((one) => one.id === id)
  const own = (id: number | null, text: string | null): string => [fieldOf(id)?.name, shown(fieldOf(id), text ?? '')].filter(Boolean).join(': ')
  const span = ({ if_field, if_least, if_most }: Workflow): string => {
    const field = fieldOf(if_field)
    const ends = [if_least ? `${t('own.least')} ${shown(field, if_least)}` : '', if_most ? `${t('own.most')} ${shown(field, if_most)}` : '']
    return [field?.name, ...ends].filter(Boolean).join(' ')
  }
  const dayOf = ({ moment, days }: Workflow): string => {
    if (moment === 'changed') return t('rule.changed')
    if (moment === 'fits') return ''
    return days === 0 ? t('rule.day.same') : fill(days > 0 ? 'rule.day.after' : 'rule.day.before', { days: String(Math.abs(days)) })
  }
  return (rule: Workflow): string => {
    const place = rule.place === null ? '' : (folders.find(({ id }) => id === rule.place)?.name ?? t('rule.gone'))
    const taken = nameOf(tags, rule.takes)
    const named = nameOf(senders, rule.names)
    const conditions = [nameOf(senders, rule.sender), rule.words, nameOf(kinds, rule.is_kind), nameOf(tags, rule.has_tag), place, rule.if_holds ? own(rule.if_field, rule.if_holds) : span(rule), own(rule.day_field, null), dayOf(rule)]
    const results = [
      nameOf(tags, rule.tag),
      nameOf(kinds, rule.kind),
      named ? fill('rule.from.name', { name: named }) : '',
      own(rule.own, rule.own_text),
      taken ? fill('rule.without', { name: taken }) : '',
      rule.tells_me || rule.people.length > 0 ? t('rule.told') : '',
    ]
    return `${conditions.filter(Boolean).join(' + ')} → ${results.filter(Boolean).join(', ')}`
  }
}

const wantedOf = (rule: Workflow): Shelf['wanted'] => ({ ...NOTHING, sender: rule.sender, words: rule.words, kind: rule.is_kind, tag: rule.has_tag, place: rule.place, own: trialText([{ field: rule.if_field, holds: rule.if_holds ?? '', least: rule.if_least ?? '', most: rule.if_most ?? '', empty: false }]) })

export function Rules({ shelf, browsing, entry, onAsk }: Given) {
  const t = useT()
  const ruleName = useRuleName(shelf)
  const { typed } = useOwn()
  const [editing, setEditing] = useState<{ id: number | null; draft: Draft } | null>(null)
  const choose = (rule: Workflow, what: string) => {
    if (what === 'change') setEditing({ id: rule.id, draft: draftOf(rule, shelf, typed) })
    else onAsk({ path: `/rules/${rule.id}`, title: ruleName(rule), text: t('rule.remove.text'), label: t('delete') })
  }
  return (
    <>
      {shelf.folders.length > 0 ? (
        <NavSection title={t('rules')} action={t('rule.add')} onAction={() => setEditing({ id: null, draft: BLANK })}>
          {shelf.rules.map((rule) => (
            <NavItem
              key={rule.id}
              label={ruleName(rule)}
              icon={rule.tells_me || rule.people.length > 0 ? 'bell' : 'tag'}
              {...entry(wantedOf(rule))}
              active={hasCondition(draftOf(rule, shelf, typed)) && entry(wantedOf(rule)).active}
              menu={[
                { id: 'change', label: t('rule.change'), icon: 'edit' },
                { id: 'delete', label: t('rule.remove'), icon: 'trash', danger: true },
              ]}
              onChoose={(what) => choose(rule, what)}
            />
          ))}
        </NavSection>
      ) : null}
      {editing ? <Rule id={editing.id} start={editing.draft} shelf={shelf} browsing={browsing} onClose={() => setEditing(null)} /> : null}
    </>
  )
}
