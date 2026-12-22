import { AppHeader, Button, Empty, IconButton, List, ListItem, Menu, Text, useEffect, useState, useT, useVisit } from '@a-cloud/ui'
import { useAct, useAsk, type Act } from '../shared/act.ts'
import { named } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { reaches, type FrameData, type Node, type Space } from '../shared/types.ts'

export type SpacePagesData = { frame: FrameData; nodes: Node[] }
type Shown = Node & { depth: number; open: boolean; before: number | null; after: number | null; last: boolean }

export function flatten(nodes: Node[], below: Record<number, Node[]>, depth = 0): Shown[] {
  return nodes.flatMap((node, at) => {
    const held = below[node.id]
    const row = { ...node, depth, open: held !== undefined, before: nodes[at - 1]?.id ?? null, after: nodes[at + 2]?.id ?? null, last: at === nodes.length - 1 }
    return [row, ...(held ? flatten(held, below, depth + 1) : [])]
  })
}

function PageRow({ row, writable, onAction }: { row: Shown; writable: boolean; onAction: (action: string) => void }) {
  const t = useT()
  return (
    <ListItem
      title={named(row.emoji, row.title || t('untitled'))}
      to={`/pages/${row.id}`}
      leading={row.depth > 0 ? [{ kind: 'text', text: '\u2003'.repeat(Math.min(row.depth, 8)) + '└', tone: 'subtle' }] : undefined}
      trailing={row.published ? undefined : [{ kind: 'chip', label: t('page.unpublished'), signal: 'amber' }]}
      actions={[
        ...(row.children ? [{ id: 'open', icon: 'list' as const, label: t(row.open ? 'tree.collapse' : 'tree.expand'), pressed: row.open }] : []),
        ...(writable
          ? [
              { id: 'add', icon: 'plus' as const, label: t('tree.addChild') },
              { id: 'up', icon: 'priority-high' as const, label: t('tree.up'), disabled: row.before === null },
              { id: 'down', icon: 'priority-low' as const, label: t('tree.down'), disabled: row.last },
            ]
          : []),
      ]}
      onAction={onAction}
    />
  )
}

function Header({ space, act }: { space: Space; act: Act }) {
  const t = useT()
  const visit = useVisit()
  const mark = (name: string, on: boolean) => void act.run('put', `/spaces/${space.key}/marks/${name}`, { on }, t(`space.${name}.${on ? 'on' : 'off'}`))
  return (
    <AppHeader title={named(space.emoji, space.name)} colour={space.emoji === '' ? space.colour : undefined}>
      <IconButton icon="star" label={t(space.starred ? 'space.unstar' : 'space.star')} pressed={space.starred} onPress={() => mark('star', !space.starred)} />
      <IconButton icon="bell" label={t(space.watching ? 'space.unwatch' : 'space.watch')} pressed={space.watching} onPress={() => mark('watch', !space.watching)} />
      <Menu label={t('space.menu')} icon="more" items={[{ id: 'link', label: t('page.link'), icon: 'link', copy: `/spaces/${space.key}` }, { id: 'export', label: t('space.export'), icon: 'download' }]} onChoose={(id) => (id === 'export' ? void visit('get', `/spaces/${space.key}/export`) : undefined)} />
    </AppHeader>
  )
}

export function SpacePages({ frame, nodes }: SpacePagesData) {
  const t = useT()
  const act = useAct()
  const ask = useAsk()
  const [below, setBelow] = useState<Record<number, Node[]>>({})
  const { space } = frame
  const load = async (id: number) => ({ [id]: await ask<Node[]>(`/spaces/${space?.key}/children/${id}`, []) })
  useEffect(() => {
    void Promise.all(Object.keys(below).map((id) => load(Number(id)))).then((loaded) => setBelow(Object.assign({}, ...loaded)))
  }, [nodes])
  if (!space) return null
  const writable = reaches(space.role, 'edit') && !space.archived
  const toggle = async (row: Shown) => {
    const { [row.id]: held, ...rest } = below
    setBelow(held ? rest : { ...below, ...(await load(row.id)) })
  }
  const add = (parent: number | null) => void act.run('post', '/pages', { space: space.id, parent, title: '', template: '' })
  const move = (row: Shown, before: number | null) => void act.run('post', `/pages/${row.id}/move`, { space: space.id, parent: row.parent, before })
  const choose = (row: Shown, action: string) => {
    if (action === 'open') void toggle(row)
    if (action === 'add') add(row.id)
    if (action === 'up') move(row, row.before)
    if (action === 'down') move(row, row.after)
  }
  return (
    <Frame title={space.name} frame={frame} at="pages" act={act}>
      <Header space={space} act={act} />
      {space.description === '' ? null : <Text tone="muted">{space.description}</Text>}
      {nodes.length === 0 ? (
        <Empty icon="note" title={t('pages.empty')} body={writable ? t('pages.empty.body') : undefined}>
          {writable ? <Button onPress={() => add(null)}>{t('page.new')}</Button> : null}
        </Empty>
      ) : (
        <List label={t('nav.all')}>
          {flatten(nodes, below).map((row) => (
            <PageRow key={row.id} row={row} writable={writable} onAction={(action) => choose(row, action)} />
          ))}
        </List>
      )}
    </Frame>
  )
}
