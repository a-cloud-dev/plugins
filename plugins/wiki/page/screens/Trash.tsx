import { AppHeader, Empty, List, ListItem, Section, useFormat, useState, useT } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { named } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import type { FrameData } from '../shared/types.ts'

type Removed = { id: number; title: string; emoji: string; state: string; state_at: string; below: number }
type RemovedFile = { id: number; name: string; size: number; page: number; title: string; older: number; deleted_at: string }
export type TrashData = { frame: FrameData; trashed: Removed[]; archived: Removed[]; files: RemovedFile[] }

export function Trash({ frame, trashed, archived, files }: TrashData) {
  const t = useT()
  const { fill, when, size } = useFormat()
  const act = useAct()
  const [doomed, setDoomed] = useState<{ path: string; question: string } | null>(null)
  const choose = (page: Removed, action: string) => {
    if (action === 'restore') void act.run('put', `/pages/${page.id}/state`, { state: 'current' }, t('trash.restored'))
    else setDoomed({ path: `/pages/${page.id}`, question: fill('trash.sure', { title: page.title || t('untitled') }) })
  }
  const purge = (path: string) => void act.run('delete', path, undefined, t('trash.purged')).then(() => setDoomed(null))
  const chooseFile = (file: RemovedFile, action: string) => {
    if (action === 'restore') void act.run('put', `/attachments/${file.id}/restore`, undefined, t('trash.restored'))
    else setDoomed({ path: `/attachments/${file.id}/purge`, question: fill('trash.sure.file', { title: file.name }) })
  }
  const asked = (path: string) => (doomed?.path === path ? <Confirm question={doomed.question} action={t('trash.purge')} busy={act.busy} onConfirm={() => purge(path)} onCancel={() => setDoomed(null)} /> : undefined)
  const rows = (pages: Removed[]) =>
    pages.map((page) => (
      <ListItem
        key={`/pages/${page.id}`}
        title={named(page.emoji, page.title || t('untitled'))}
        description={page.below > 0 ? fill('trash.below', { n: page.below }) : undefined}
        meta={when(page.state_at)}
        to={`/pages/${page.id}`}
        actions={[{ id: 'restore', icon: 'clock', label: t('trash.restore') }, ...(page.state === 'trashed' ? [{ id: 'purge', icon: 'trash' as const, label: t('trash.purge'), danger: true }] : [])]}
        onAction={(action) => choose(page, action)}
        below={asked(`/pages/${page.id}`)}
      />
    ))
  const fileRows = files.map((file) => (
    <ListItem
      key={`/attachments/${file.id}/purge`}
      title={file.name}
      description={[file.title || t('untitled'), size(file.size), ...(file.older > 0 ? [fill('attach.versions', { n: file.older })] : [])].join(' · ')}
      meta={when(file.deleted_at)}
      leading={[{ kind: 'icon', icon: 'paperclip', label: t('attach') }]}
      to={`/pages/${file.page}`}
      actions={[
        { id: 'restore', icon: 'clock', label: t('trash.restore') },
        { id: 'purge', icon: 'trash', label: t('trash.purge'), danger: true },
      ]}
      onAction={(action) => chooseFile(file, action)}
      below={asked(`/attachments/${file.id}/purge`)}
    />
  ))
  return (
    <Frame title={t('space.trash')} frame={frame} at="trash" act={act}>
      <AppHeader title={t('space.trash')} />
      {trashed.length + archived.length + files.length === 0 ? <Empty icon="trash" title={t('trash.empty')} body={t('trash.empty.body')} /> : null}
      {trashed.length > 0 ? (
        <Section title={t('trash.trashed')}>
          <List>{rows(trashed)}</List>
        </Section>
      ) : null}
      {files.length > 0 ? (
        <Section title={t('trash.files')}>
          <List>{fileRows}</List>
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
