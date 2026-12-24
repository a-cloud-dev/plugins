import { FileBar, useT, useVisit } from '@a-cloud/ui'
import { post, type Frame, type Talk } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import { pathFound, searchPath, toldSearch } from '../shared/finding.ts'
import { doingOf, placedOf, starOf } from '../shared/more.ts'
import { isChannel, pathOf, titleOf } from '../shared/rooms.ts'
import { presenceText, SIGNAL_OF, statusText } from '../shared/status.ts'

type Props = { data: Talk; frame: Frame; act: Act; onKey: (does: string) => void }

const pictureOf = (kind: string): string => (kind === 'direct' ? 'person.svg' : kind === 'channel' ? 'channel.svg' : kind === 'meeting' ? 'meeting.svg' : 'group.svg')

function useStatus({ frame, room, head }: Talk) {
  const t = useT()
  const other = room.kind === 'direct' ? head.members.find((member) => member.person !== frame.me) : undefined
  if (!other) return undefined
  const text = [presenceText(other.status, t) || t('presence.available'), statusText(other.status)].filter(Boolean).join(' · ')
  return other.status.presence in SIGNAL_OF ? { text, icon: 'user' as const, signal: SIGNAL_OF[other.status.presence] } : undefined
}

export function Bar({ data, frame, act, onKey }: Props) {
  const t = useT()
  const visit = useVisit()
  const { room, head, thread } = data
  const status = useStatus(data)
  const inThread = thread !== null && data.files === null
  const placed = placedOf(room, head, frame)
  const open = (panel: string) => void visit('get', pathOf(room.id, { at: data.at, thread: inThread ? thread.root : null, list: data.list, panel }), undefined, { background: true })
  const follow = () => {
    if (thread) void act.run(post(`/c/${room.id}/follow`), { event: thread.root, on: !thread.following }, t(thread.following ? 'thread.unfollowed' : 'thread.followed'))
  }
  const choose = (id: string) => {
    const doing = doingOf(id, placed)
    const found = pathFound(id)
    if (found) act.go(found)
    else if (doing) void act.run(post(doing.path), doing.input, doing.done && t(doing.done))
    else if (id === 'follow') follow()
    else if (id === 'here') here('')
    else if (id === 'members' || id === 'pins' || id === 'about') open(id)
    else onKey(id)
  }
  const back = () => {
    if (inThread) void visit('get', pathOf(room.id, { at: data.at, list: data.list }), undefined, { background: true })
    else act.go(data.list ? '/activity' : isChannel(room) ? '/teams' : '/')
  }
  const here = (words: string) => act.go(searchPath(`in:"${room.name}" ${words}`))
  const { placeholder, commands } = toldSearch(frame, t)
  const name = titleOf(room, t('room.nameless'))
  return (
    <FileBar
      title={inThread ? `${t('thread.title')} · ${name}` : name}
      icon={{ asset: pictureOf(room.kind) }}
      back={{ label: t(inThread ? 'thread.close' : 'chat.back') }}
      status={inThread ? undefined : status}
      end={[
        ...(inThread ? [{ id: 'follow', label: t(thread.following ? 'thread.unfollow' : 'thread.follow'), icon: 'bell' as const }] : []),
        { id: 'members', label: t('panel.members'), icon: 'people', count: head.members.filter((member) => member.membership === 'join').length },
        { id: 'about', label: t('panel.about'), icon: 'settings' },
        { id: 'pins', label: t('panel.pins'), icon: 'link' },
        { id: 'here', label: t('keys.searchHere'), icon: 'search' },
        { ...starOf(placed, t), icon: 'star' },
      ]}
      search={{ placeholder, commands }}
      onSearch={here}
      onAction={choose}
      onBack={back}
    />
  )
}
