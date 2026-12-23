import { AppHeader, IconButton, Menu, Spacer, useT } from '@a-cloud/ui'
import { post, type Frame, type RoomHead, type RoomLine } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import { pathOf, titleOf } from '../shared/rooms.ts'

type Props = { frame: Frame; room: RoomLine; head: RoomHead; panel: string | null; pins: number; act: Act; onPanel: (panel: string | null) => void }

export function Header({ frame, room, head, panel, pins, act, onPanel }: Props) {
  const t = useT()
  const at = `/c/${room.id}` as const
  const toggle = (wanted: string) => onPanel(panel === wanted ? null : wanted)
  const joined = head.members.filter((member) => member.membership === 'join').length
  const place = (input: object) => void act.run(post(`${at}/place`), input)
  const chooseNotify = (notify: string) => void act.run(post(`${at}/notify`), { notify }, t(`notify.${notify}`))
  const more = [
    ...frame.shelves.filter((shelf) => shelf.id !== room.shelf).map((shelf) => ({ id: `into:${shelf.id}`, label: `${t('shelf.into')} ${shelf.name}`, icon: 'folder' as const })),
    ...(room.shelf === null ? [] : [{ id: 'out', label: t('shelf.out'), icon: 'folder' as const }]),
    { id: 'link', label: t('channel.link'), icon: 'link' as const, copy: pathOf(room.id) },
    { id: 'about', label: t('panel.about'), icon: 'settings' as const, separator: true },
  ]
  const choose = (id: string) => {
    if (id === 'about') onPanel('about')
    else if (id === 'out') place({ shelf: null, moved: true })
    else if (id.startsWith('into:')) place({ shelf: Number(id.slice(5)), moved: true })
  }
  return (
    <AppHeader title={titleOf(room, t('room.nameless'))}>
      <IconButton icon="star" label={t(room.starred ? 'star.undo' : 'star.do')} pressed={room.starred} onPress={() => place({ starred: !room.starred })} />
      <Spacer />
      <IconButton icon="people" label={t('panel.members')} count={joined} pressed={panel === 'members'} onPress={() => toggle('members')} />
      <IconButton icon="flag" label={t('panel.pins')} count={pins + head.bookmarks.length || undefined} pressed={panel === 'pins'} onPress={() => toggle('pins')} />
      <Menu label={t('notify.title')} icon="bell" items={['everything', 'mentions', 'nothing'].map((id) => ({ id, label: t(`notify.${id}`), checked: head.notify === id }))} onChoose={chooseNotify} />
      <Menu label={t('more')} icon="more" items={more} onChoose={choose} />
    </AppHeader>
  )
}
