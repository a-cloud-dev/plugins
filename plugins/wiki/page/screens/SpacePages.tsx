import { AppHeader, Button, Empty, IconButton, Menu, Section, Spacer, Text, useT, useVisit } from '@a-cloud/ui'
import { useAct, type Act } from '../shared/act.ts'
import { named } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { PageTree } from '../shared/PageTree.tsx'
import { reaches, type FrameData, type Space } from '../shared/types.ts'

export type SpacePagesData = { frame: FrameData }

function Header({ space, act }: { space: Space; act: Act }) {
  const t = useT()
  const visit = useVisit()
  const mark = (name: string, on: boolean) => void act.run('put', `/spaces/${space.key}/marks/${name}`, { on }, t(`space.${name}.${on ? 'on' : 'off'}`))
  return (
    <AppHeader title={named(space.emoji, space.name)} colour={space.emoji === '' ? space.colour : undefined}>
      <Spacer />
      <IconButton icon="star" label={t(space.starred ? 'space.unstar' : 'space.star')} pressed={space.starred} onPress={() => mark('star', !space.starred)} />
      <IconButton icon="bell" label={t(space.watching ? 'space.unwatch' : 'space.watch')} pressed={space.watching} onPress={() => mark('watch', !space.watching)} />
      <Menu label={t('space.menu')} icon="more" items={[{ id: 'link', label: t('page.link'), icon: 'link', copy: `/spaces/${space.key}` }, { id: 'export', label: t('space.export'), icon: 'download' }]} onChoose={(id) => (id === 'export' ? void visit('get', `/spaces/${space.key}/export`) : undefined)} />
    </AppHeader>
  )
}

export function SpacePages({ frame }: SpacePagesData) {
  const t = useT()
  const act = useAct()
  const { space } = frame
  if (!space) return null
  const writable = reaches(space.role, 'edit') && !space.archived
  const add = (parent: number | null) => void act.run('post', '/pages', { space: space.id, parent, title: '', template: '' })
  return (
    <Frame title={space.name} frame={frame} at="pages" act={act} readable>
      <Header space={space} act={act} />
      {space.description === '' ? null : <Text tone="muted">{space.description}</Text>}
      {frame.tree.length === 0 ? (
        <Empty icon="note" title={t('pages.empty')} body={writable ? t('pages.empty.body') : undefined}>
          {writable ? <Button onPress={() => add(null)}>{t('page.new')}</Button> : null}
        </Empty>
      ) : (
        <Section title={t('nav.all')} hint={writable ? t('pages.order') : undefined}>
          <PageTree frame={frame} act={act} onAdd={add} />
        </Section>
      )}
    </Frame>
  )
}
