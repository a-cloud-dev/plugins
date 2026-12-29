import { AppHeader, Empty, List, ListItem, Row, Select, Text, useFormat, useT, useVisit } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { useFilter } from '../shared/filter.ts'
import { named } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { turning, type Part } from '../shared/part.ts'
import { reaches, type Attachment, type FrameData } from '../shared/types.ts'

type Filter = { q: string; kind: string; sort: string; page: string }
type HeldFile = { file: Attachment; page: number; title: string; emoji: string }
export type SpaceFilesData = { frame: FrameData; filter: Filter; files: HeldFile[]; count: number; size: number; part: Part | null }

const KINDS = ['document', 'picture', 'media']
const SORTS = ['size', 'name']

export function SpaceFiles({ frame, filter, files, count: held, size: weight, part }: SpaceFilesData) {
  const t = useT()
  const { fill, many, when, size } = useFormat()
  const act = useAct()
  const visit = useVisit()
  const { asked, change } = useFilter(`/spaces/${frame.space?.key}/files`, filter, ['files', 'count', 'size', 'part', 'filter'])
  const canEdit = reaches(frame.space?.role, 'edit') && !frame.space?.archived
  const actions = [{ id: 'page', icon: 'note' as const, label: t('files.page') }, ...(canEdit ? [{ id: 'remove', icon: 'trash' as const, danger: true, label: t('attach.delete') }] : [])]
  const remove = async (id: number) => {
    if (await act.run('delete', `/attachments/${id}`)) act.offer(t('attach.gone'), () => act.run('put', `/attachments/${id}/restore`))
  }
  const choose = ({ page, file }: HeldFile, action: string) => {
    if (action === 'page') void visit('get', `/pages/${page}`)
    else void remove(file.id)
  }
  const about = ({ file, title, emoji }: HeldFile) => [fill('files.at', { title: named(emoji, title || t('untitled')) }), size(file.size), file.person.name].join(' · ')
  const isNarrowed = filter.q !== '' || filter.kind !== ''
  return (
    <Frame title={t('files')} frame={frame} at="files" act={act} finder={{ value: asked.q, placeholder: t('files.filter'), onType: (q) => change({ q }) }}>
      <AppHeader title={t('files')} />
      {files.length === 0 && !isNarrowed ? (
        <Empty icon="paperclip" title={t('files.empty')} body={t('files.empty.body')} />
      ) : (
        <Row gap={2} wrap>
          <Select label={t('files.kind')} compact value={asked.kind} onChange={(kind) => change({ kind })} options={[{ value: '', label: t('files.kind.all') }, ...KINDS.map((value) => ({ value, label: t(`files.kind.${value}`) }))]} />
          <Select label={t('files.sort')} compact value={asked.sort} onChange={(sort) => change({ sort })} options={[{ value: '', label: t('files.sort.new') }, ...SORTS.map((value) => ({ value, label: t(`files.sort.${value}`) }))]} />
          {held > 0 ? <Text tone="muted">{many('files.about', held, { size: size(weight) })}</Text> : null}
        </Row>
      )}
      {files.length === 0 && isNarrowed ? <Empty icon="paperclip" title={t('files.none')} /> : null}
      {files.length > 0 ? (
        <List label={t('files')} {...turning(part, (page) => change({ page }))}>
          {files.map((one) => (
            <ListItem
              key={one.file.id}
              title={one.file.name}
              description={about(one)}
              meta={when(one.file.created_at)}
              file={`file-${one.file.id}`}
              leading={[{ kind: 'icon', icon: 'paperclip', label: t('attach') }]}
              actions={actions}
              onAction={(action) => choose(one, action)}
            />
          ))}
        </List>
      ) : null}
    </Frame>
  )
}
