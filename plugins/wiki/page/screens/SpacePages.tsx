import { AppHeader, Button, Empty, FileField, IconButton, Menu, Row, Section, Spacer, Text, useState, useT, useVisit } from '@a-cloud/ui'
import { useAct, type Act } from '../shared/act.ts'
import { fill, named } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { PageTree, useRelocate } from '../shared/PageTree.tsx'
import { reaches, type FrameData, type Space } from '../shared/types.ts'

export type SpacePagesData = { frame: FrameData }

function Import({ space, onDone }: { space: Space; onDone: () => void }) {
  const t = useT()
  const visit = useVisit()
  const [error, setError] = useState<string | undefined>()
  const [files, setFiles] = useState<readonly { id: string }[]>([])
  const [busy, setBusy] = useState(false)
  const send = async () => {
    setBusy(true)
    const [failure] = Object.values(await visit('post', `/spaces/${space.key}/import`, {}, { files: files.map((file) => file.id) }))
    setBusy(false)
    setError(failure)
    if (failure === undefined) onDone()
  }
  return (
    <Section title={t('import')} hint={t('import.help')}>
      <FileField label={t('import.files')} accept=".zip,.docx,.md,.markdown,.txt,.html,.htm" multiple error={error} onChange={setFiles} />
      <Row gap={2}>
        <Button variant="filled" disabled={busy || files.length === 0} onPress={() => void send()}>
          {files.length > 1 ? fill(t('import.many'), { n: files.length }) : t('import')}
        </Button>
        <Button onPress={onDone}>{t('cancel')}</Button>
      </Row>
    </Section>
  )
}

function Header({ space, act, onImport }: { space: Space; act: Act; onImport?: () => void }) {
  const t = useT()
  const visit = useVisit()
  const mark = (name: string, on: boolean) => void act.run('put', `/spaces/${space.key}/marks/${name}`, { on })
  const items = [
    { id: 'link', label: t('page.link'), icon: 'link' as const, copy: `/spaces/${space.key}` },
    { id: 'export', label: t('space.export'), icon: 'download' as const },
    ...(onImport ? [{ id: 'several', label: t('several'), icon: 'checklist' as const }, { id: 'import', label: t('import'), icon: 'plus' as const }] : []),
  ]
  const choose = (id: string) => {
    if (id === 'export') void visit('get', `/spaces/${space.key}/export`)
    if (id === 'several') void visit('get', `/spaces/${space.key}/several`)
    if (id === 'import') onImport?.()
  }
  return (
    <AppHeader title={named(space.emoji, space.name)} colour={space.emoji === '' ? space.colour : undefined}>
      <Spacer />
      <IconButton icon="star" label={t(space.starred ? 'space.unstar' : 'space.star')} pressed={space.starred} onPress={() => mark('star', !space.starred)} />
      <IconButton icon="bell" label={t(space.watching ? 'space.unwatch' : 'space.watch')} pressed={space.watching} onPress={() => mark('watch', !space.watching)} />
      <Menu label={t('space.menu')} icon="more" items={items} onChoose={choose} />
    </AppHeader>
  )
}

export function SpacePages({ frame }: SpacePagesData) {
  const t = useT()
  const act = useAct()
  const relocate = useRelocate(frame, act)
  const [importing, setImporting] = useState(false)
  const { space } = frame
  if (!space) return null
  const writable = reaches(space.role, 'edit') && !space.archived
  const add = (parent: number | null) => void act.run('post', '/pages', { space: space.id, parent, title: '', template: '' })
  return (
    <Frame title={space.name} frame={frame} at="pages" act={act} readable>
      <Header space={space} act={act} onImport={writable ? () => setImporting(true) : undefined} />
      {importing ? <Import space={space} onDone={() => setImporting(false)} /> : null}
      {space.description === '' ? null : <Text tone="muted">{space.description}</Text>}
      {frame.tree.length === 0 ? (
        <Empty icon="note" title={t('pages.empty')} body={writable ? t('pages.empty.body') : undefined}>
          {writable ? <Button onPress={() => add(null)}>{t('page.new')}</Button> : null}
        </Empty>
      ) : (
        <Section title={t('nav.all')} hint={writable ? t('pages.order') : undefined}>
          <PageTree frame={frame} act={act} onAdd={add} onRelocate={relocate.open} />
        </Section>
      )}
      {relocate.dialog}
    </Frame>
  )
}
