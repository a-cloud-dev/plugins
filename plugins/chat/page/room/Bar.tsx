import { AppHeader, IconButton, useT, useVisit } from '@a-cloud/ui'
import { post, type Frame, type Talk } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import { doingOf, placedOf, starOf } from '../shared/more.ts'
import { calledOf, isChannel, pathOf } from '../shared/rooms.ts'

type Props = { data: Talk; frame: Frame; act: Act; onHere: (words: string) => void; children?: Parameters<typeof AppHeader>[0]['children'] }

export function Bar({ data, frame, act, onHere, children }: Props) {
  const t = useT()
  const visit = useVisit()
  const { room, head, thread } = data
  const inThread = thread !== null && data.files === null
  const folder = data.files?.folder ?? null
  const placed = placedOf(room, head, frame)
  const star = starOf(placed, t)
  const name = calledOf(room, frame.name, t)
  const open = (panel: string) => void visit('get', pathOf(room.id, { at: data.at, thread: inThread ? thread.root : null, list: data.list, panel }), undefined, { background: true })
  const follow = () => {
    if (thread) void act.run(post(`/c/${room.id}/follow`), { event: thread.root, on: !thread.following }, t(thread.following ? 'thread.unfollowed' : 'thread.followed'))
  }
  const pin = () => {
    const doing = doingOf(star.id, placed)
    if (doing) void act.run(post(doing.path), doing.input, doing.done && t(doing.done))
  }
  const back = () => {
    if (inThread) void visit('get', pathOf(room.id, { at: data.at, list: data.list }), undefined, { background: true })
    else if (folder !== null) void visit('get', pathOf(room.id, { list: data.list, panel: 'files' }), undefined, { background: true })
    else act.go(data.list ? '/activity' : isChannel(room) ? '/teams' : '/')
  }
  const list = data.list ? 'nav.activity' : isChannel(room) ? 'nav.teams' : 'nav.chat'
  return (
    <AppHeader title={inThread ? `${t('thread.title')} · ${name}` : name} back={inThread || folder !== null ? name : t(list)} onBack={back}>
      {children}
      {inThread ? <IconButton icon="bell" label={t(thread.following ? 'thread.unfollow' : 'thread.follow')} onPress={follow} /> : null}
      <IconButton icon="people" label={t('panel.members')} count={head.members.filter((member) => member.membership === 'join').length} onPress={() => open('members')} />
      <IconButton icon="settings" label={t('panel.about')} onPress={() => open('about')} />
      <IconButton icon="link" label={t('panel.pins')} onPress={() => open('pins')} />
      <IconButton icon="search" label={t('keys.searchHere')} onPress={() => onHere('')} />
      <IconButton icon="star" label={star.label} onPress={pin} />
    </AppHeader>
  )
}
