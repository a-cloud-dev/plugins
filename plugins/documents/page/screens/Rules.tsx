import { NavItem, NavSection, useFormat, useState, useT } from '@a-cloud/ui'
import type { Shelf, Workflow } from '../generated.ts'
import { Rule } from './Rule.tsx'
import { BLANK, draftOf, type Draft } from './draft.ts'
import { nameOf } from './said.ts'
import type { Asking, Entry } from './Side.tsx'
import type { Browsing } from './useShelf.ts'
import { NOTHING } from './wanted.ts'

type Given = { shelf: Shelf; browsing: Browsing; entry: Entry; onAsk: (asking: Asking) => void }

function useRuleName({ senders, kinds, tags, folders }: Shelf) {
  const t = useT()
  const { fill } = useFormat()
  const dayOf = ({ moment, days }: Workflow): string => {
    if (moment === 'changed') return t('rule.changed')
    if (moment === 'fits') return ''
    return days === 0 ? t('rule.day.same') : fill(days > 0 ? 'rule.day.after' : 'rule.day.before', { days: String(Math.abs(days)) })
  }
  return (rule: Workflow): string => {
    const place = rule.place === null ? '' : (folders.find(({ id }) => id === rule.place)?.name ?? t('rule.gone'))
    const taken = nameOf(tags, rule.takes)
    const named = nameOf(senders, rule.names)
    const conditions = [nameOf(senders, rule.sender), rule.words, nameOf(kinds, rule.is_kind), nameOf(tags, rule.has_tag), place, dayOf(rule)]
    const results = [
      nameOf(tags, rule.tag),
      nameOf(kinds, rule.kind),
      named ? fill('rule.from.name', { name: named }) : '',
      taken ? fill('rule.without', { name: taken }) : '',
      rule.tells_me || rule.people.length > 0 ? t('rule.told') : '',
    ]
    return `${conditions.filter(Boolean).join(' + ')} → ${results.filter(Boolean).join(', ')}`
  }
}

export function Rules({ shelf, browsing, entry, onAsk }: Given) {
  const t = useT()
  const ruleName = useRuleName(shelf)
  const [editing, setEditing] = useState<{ id: number | null; draft: Draft } | null>(null)
  const choose = (rule: Workflow, what: string) => {
    if (what === 'change') setEditing({ id: rule.id, draft: draftOf(rule, shelf) })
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
              {...entry({ ...NOTHING, sender: rule.sender, words: rule.words, kind: rule.is_kind, tag: rule.has_tag, place: rule.place })}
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
