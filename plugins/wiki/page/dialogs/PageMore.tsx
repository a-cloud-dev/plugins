import { Dialog, List, ListItem, Section, Stack, Switch, useFormat, useT, useVisit, type IconName } from '@a-cloud/ui'
import type { Tool } from '../page/Header.tsx'
import type { Act } from '../shared/act.ts'
import { setShortcut } from '../shared/Shortcuts.tsx'
import type { FrameData, PageInfo } from '../shared/types.ts'

type Props = { page: PageInfo; frame: FrameData; act: Act; canEdit: boolean; wide: boolean; onWide: () => void; onTool: (tool: Tool) => void; onClose: () => void }
type Row = { id: string; label: string; icon: IconName; onPress: () => void }

function Rows({ title, rows, children }: { title: string; rows: (Row | false)[]; children?: Parameters<typeof Section>[0]['children'] }) {
  const shown = rows.filter((row) => row !== false)
  return (
    <Section title={title}>
      <Stack gap={2}>
        {shown.length === 0 ? null : (
          <List>
            {shown.map(({ id, label, icon, onPress }) => (
              <ListItem key={id} title={label} leading={[{ kind: 'icon', icon, label }]} onPress={onPress} />
            ))}
          </List>
        )}
        {children}
      </Stack>
    </Section>
  )
}

export function PageMore({ page, frame, act, canEdit, wide, onWide, onTool, onClose }: Props) {
  const t = useT()
  const { fill } = useFormat()
  const visit = useVisit()
  const isPage = !frame.post
  const isShortcut = frame.shortcuts.some((one) => one.page === page.id)
  const mayHandOver = page.me.id === page.owner.id || page.role === 'admin'
  const follow = (on: boolean) => void act.run('put', `/following/${page.owner.id}`, { on }, { done: fill(`follow.${on ? 'on' : 'off'}`, { name: page.owner.name }) })
  const makeHome = () => void act.run('put', `/pages/${page.id}/home`, {}, { done: t('page.home.done') }).then(onClose)
  const { space } = frame
  return (
    <Dialog title={t('page.settings')} open onClose={onClose}>
      <Stack gap={4}>
        {canEdit ? (
          <Rows
            title={t('more.page')}
            rows={[
              { id: 'look', label: t('page.look'), icon: 'star', onPress: () => onTool('look') },
              { id: 'attach', label: t('attach.add'), icon: 'paperclip', onPress: () => onTool('attach') },
              page.posted_at !== null && { id: 'day', label: t('blog.day'), icon: 'calendar', onPress: () => onTool('day') },
              page.published && isPage && mayHandOver && { id: 'owner', label: t('owner.title'), icon: 'people', onPress: () => onTool('owner') },
              page.published && { id: 'watchers', label: t('watchers.title'), icon: 'bell', onPress: () => onTool('watchers') },
            ]}
          />
        ) : null}
        {canEdit ? (
          <Rows
            title={t('more.space')}
            rows={[
              { id: 'template', label: t('template.save'), icon: 'note', onPress: () => onTool('template') },
              page.published && { id: 'excerpt', label: t('page.excerpt'), icon: 'note', onPress: () => onTool('excerpt') },
              isPage && space?.home !== page.id && { id: 'home', label: t('page.home'), icon: 'app', onPress: makeHome },
            ]}
          >
            {space && page.published && page.role === 'admin' ? <Switch label={t('shortcuts.page')} checked={isShortcut} onChange={(on) => setShortcut(act, space, page.id, on)} /> : null}
          </Rows>
        ) : null}
        <Rows title={t('more.you')} rows={[isPage && { id: 'below', label: t('search.below'), icon: 'search', onPress: () => void visit('get', `/search?under=${page.id}`) }]}>
          <Switch label={t('page.wide')} checked={wide} onChange={onWide} />
          {page.following === null ? null : <Switch label={fill('page.follow', { name: page.owner.name })} checked={page.following} onChange={follow} />}
        </Rows>
      </Stack>
    </Dialog>
  )
}
