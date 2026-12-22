import { AppHeader, Empty, List, ListItem, Section, useState, useT } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { fill, named, when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import type { FrameData } from '../shared/types.ts'

type Removed = { id: number; title: string; emoji: string; state: string; state_at: string; below: number }
export type TrashData = { frame: FrameData; trashed: Removed[]; archived: Removed[] }

export function Trash({ frame, trashed, archived }: TrashData) {
  const t = useT()
  const act = useAct()
  const [doomed, setDoomed] = useState<number | null>(null)
  const choose = (page: Removed, action: string) => {
    if (action === 'restore') void act.run('put', `/pages/${page.id}/state`, { state: 'current' }, t('trash.restored'))
    else setDoomed(page.id)
  }
  const purge = (page: Removed) => void act.run('delete', `/pages/${page.id}`, undefined, t('trash.purged')).then(() => setDoomed(null))
  const target = trashed.find((page) => page.id === doomed)
  const rows = (pages: Removed[]) =>
    pages.map((page) => (
      <ListItem
        key={page.id}
        title={named(page.emoji, page.title || t('untitled'))}
        description={page.below > 0 ? fill(t('trash.below'), { n: page.below }) : undefined}
        meta={when(t, page.state_at)}
        to={`/pages/${page.id}`}
        actions={[{ id: 'restore', icon: 'open', label: t('trash.restore') }, ...(page.state === 'trashed' ? [{ id: 'purge', icon: 'trash' as const, label: t('trash.purge'), danger: true }] : [])]}
        onAction={(action) => choose(page, action)}
      />
    ))
  return (
    <Frame title={t('space.trash')} frame={frame} at="trash" act={act}>
      <AppHeader title={t('space.trash')} colour={frame.space?.colour} />
      {trashed.length + archived.length === 0 ? <Empty icon="trash" title={t('trash.empty')} body={t('trash.empty.body')} /> : null}
      {target ? <Confirm question={fill(t('trash.sure'), { title: target.title || t('untitled') })} action={t('trash.purge')} busy={act.busy} onConfirm={() => purge(target)} onCancel={() => setDoomed(null)} /> : null}
      {trashed.length > 0 ? (
        <Section title={t('trash.trashed')}>
          <List>{rows(trashed)}</List>
        </Section>
      ) : null}
      {archived.length > 0 ? (
        <Section title={t('trash.archived')}>
          <List>{rows(archived)}</List>
        </Section>
      ) : null}
    </Frame>
  )
}
