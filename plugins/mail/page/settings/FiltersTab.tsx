import { Button, List, ListItem, Section, useState, useT } from '@a-cloud/ui'
import { FilterDialog } from '../parts/FilterDialog.tsx'
import { put, remove } from '../generated.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { fill, type Texts } from '../shared/format.ts'
import { boxOf } from '../shared/paths.ts'
import { NOTHING } from '../shared/query.ts'
import type { FilterRow, Frame } from '../shared/types.ts'
import { Forwarding } from './Forwarding.tsx'
import type { TabProps } from './tab.ts'

function deeds(t: Texts, frame: Frame, { actions }: FilterRow): string {
  const folder = frame.folders.find((one) => one.id === actions.folder)
  const labels = actions.labels.map((keyword) => frame.labels.find((label) => label.keyword === keyword)?.name ?? keyword)
  return [
    actions.trash ? t('act.trash') : '',
    actions.spam ? t('act.spam') : '',
    actions.archive ? t('act.archive') : '',
    folder ? `${t('act.move')}: ${folder.name}` : '',
    labels.length > 0 ? `${t('act.label')}: ${labels.join(', ')}` : '',
    actions.forward ? fill(t('forward.to'), { address: actions.forward }) : '',
    actions.read ? t('filter.read') : '',
    actions.star ? t('filter.star') : '',
    actions.never_spam ? t('filter.never_spam') : '',
  ]
    .filter(Boolean)
    .join(' · ')
}

export function FiltersTab({ view, teller, here }: TabProps) {
  const t = useT()
  const [asked, setAsked] = useState<{ filter?: FilterRow; removing?: boolean } | null>(null)
  const act = (filter: FilterRow, id: string) => {
    if (id !== 'pause') return setAsked({ filter, removing: id === 'remove' })
    const { conditions, actions, enabled } = filter
    void teller.run('put', put(`/filters/${filter.id}`), { conditions, actions, enabled: !enabled }, here)
  }
  return (
    <>
      <Section title={t('tab.filters')} hint={t('filter.why')}>
        <List empty={t('filter.none')}>
          {view.filters.map((filter) => (
            <ListItem
              key={filter.id}
              title={filter.query}
              description={deeds(t, view.frame, filter)}
              struck={!filter.enabled}
              leading={[{ kind: 'icon', icon: 'filter', label: t('tab.filters') }]}
              actions={[
                { id: 'edit', icon: 'edit', label: t('edit') },
                { id: 'pause', icon: filter.enabled ? 'eye' : 'check', label: t(filter.enabled ? 'filter.pause' : 'filter.resume') },
                { id: 'remove', icon: 'trash', label: t('remove') },
              ]}
              onAction={(id) => act(filter, id)}
            />
          ))}
        </List>
        <Button variant="outlined" onPress={() => setAsked({})}>{t('filter.new')}</Button>
        {asked && !asked.removing ? (
          <FilterDialog
            frame={view.frame}
            filter={asked.filter}
            start={NOTHING}
            teller={teller}
            onClose={() => setAsked(null)}
            onDone={() => {
              setAsked(null)
              void teller.reload(here)
            }}
          />
        ) : null}
        {asked?.filter && asked.removing ? <Confirm title={t('filter.remove')} why={asked.filter.query} onClose={() => setAsked(null)} onYes={() => void teller.run('delete', remove(`/filters/${asked.filter?.id}`), {}, here)} /> : null}
      </Section>
      {boxOf(view.frame.person) === '' ? <Forwarding view={view} teller={teller} here={here} /> : null}
    </>
  )
}
