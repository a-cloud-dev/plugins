import { useRef, useState } from 'react'
import { pathOf } from '../../page/shared/rooms.ts'
import { doingOf, notifyOf, shelvesOf, starOf, type Placed } from '../../page/shared/more.ts'
import { useLink, useOpen, useRun } from './context.ts'
import { Faces, RoomFace, TeamSign } from './Face.tsx'
import { Icon, Tool } from './icons.tsx'
import { isChannelRoom } from './link.ts'
import { Choices, type Choice } from './Popup.tsx'

function Calling() {
  const { data, t, tell } = useLink()
  const { inCall, room } = data
  const go = (audio: boolean) => tell('go', `/call/${room}${audio ? '?audio=true' : ''}`)
  const ring = (audio: boolean) => tell('ring', audio ? 'audio' : 'video')
  if (inCall) return <button type="button" className="button strong joining" onClick={() => go(!inCall.video)}><Icon name="video" /> {t('call.join')} · {inCall.count}</button>
  if (!data.canSend || data.alone || (!data.canBegin && data.inCall === null)) return null
  if (data.kind === 'meeting') return <button type="button" className="button strong joining" onClick={() => go(false)}><Icon name="video" /> {t('call.join')}</button>
  if (isChannelRoom(data)) return <button type="button" className="button joining" aria-label={t('meeting.meetNow')} onClick={() => go(false)}><Icon name="video" /> <span className="wide">{t('meeting.meetNow')}</span></button>
  return (
    <>
      <Tool icon="video" label={t('call.video')} onPress={() => ring(false)} />
      <Tool icon="phone" label={t('call.audio')} onPress={() => ring(true)} />
    </>
  )
}

function useMore() {
  const { data, rail, t, tell, addressOf } = useLink()
  const run = useRun()
  const placed: Placed = { room: data.room, starred: data.starred, notify: data.notify, shelf: data.shelf, shelves: rail.shelves, isChannel: isChannelRoom(data) }
  const items: Choice[] = [
    starOf(placed, t),
    { id: 'search', label: t('keys.searchHere') },
    { id: 'link', label: t('channel.link') },
    ...(data.meeting === null ? [] : [{ id: 'invite', label: t('meeting.link') }]),
    ...notifyOf(placed, t),
    ...shelvesOf(placed, t),
    { id: 'pins', label: t('panel.pins'), apart: true },
  ]
  const copy = (path: string) => void navigator.clipboard.writeText(addressOf(path)).then(() => tell('say', t('message.copied')))
  const choose = (id: string) => {
    const doing = doingOf(id, placed)
    if (doing) void run(doing.path, doing.input, doing.done)
    else if (id === 'search') tell('key', 'searchHere')
    else if (id === 'link') copy(pathOf(data.room))
    else if (id === 'invite') copy(`/join/${data.meeting}`)
    else tell('panel', id)
  }
  return { items, choose }
}

function Tabs() {
  const { data, t, tell } = useLink()
  const open = useOpen()
  const isFiles = data.files !== null
  return (
    <nav className="tabs" aria-label={t('tabs.title')}>
      <button type="button" aria-current={isFiles ? undefined : 'page'} onClick={() => tell('panel', null)}>{t(data.posts ? 'tabs.posts' : 'tabs.chat')}</button>
      <button type="button" aria-current={isFiles ? 'page' : undefined} onClick={() => tell('panel', 'files')}>{t('tabs.files')}</button>
      {data.links.slice(0, 8).map((link) => <button key={link.id} type="button" className="page" title={link.address} onClick={() => open(link.address)}>{link.title}</button>)}
      {data.canBegin ? <Tool icon="plus" label={t('tabs.add')} onPress={() => tell('panel', 'pins')} /> : null}
    </nav>
  )
}

function Slim() {
  const { data, rail } = useLink()
  const presence = rail.groups.flatMap((group) => group.rows).find((row) => row.id === data.room)?.presence
  return (
    <header className="head-bar slim">
      {presence === undefined ? null : <RoomFace name={data.title} kind={data.kind} presence={presence} />}
      <Tabs />
      <div className="doing"><Calling /></div>
    </header>
  )
}

export function Head() {
  const { barred } = useLink()
  return barred ? <Slim /> : <Full />
}

function Full() {
  const { data, t, tell } = useLink()
  const bar = useRef<HTMLElement>(null)
  const [isOpen, setOpen] = useState(false)
  const { items, choose } = useMore()
  const others = data.people.filter((name) => name !== data.name)
  const people = `${t('panel.members')}: ${data.joined}`
  return (
    <header ref={bar} className="head-bar">
      <span className="only-small"><Tool icon="back" label={t('chat.back')} onPress={() => tell('go', data.list ? '/activity' : isChannelRoom(data) ? '/teams' : '/')} /></span>
      {isChannelRoom(data) ? <TeamSign name={data.team || data.title} /> : data.kind === 'group' && others.length > 1 ? <Faces names={others} /> : <RoomFace name={data.title} kind={data.kind} />}
      <div className="who">
        <h1>{data.title}</h1>
        {data.team === '' && data.about === '' ? null : <p title={data.about}>{[data.team, data.about].filter(Boolean).join(' · ')}</p>}
      </div>
      <Tabs />
      <div className="doing">
        <Calling />
        <button type="button" className="tool wide" title={people} aria-label={people} aria-pressed={data.panel === 'members'} onClick={() => tell('panel', data.panel === 'members' ? null : 'members')}><Icon name="add" /> {data.joined}</button>
        <Tool icon="info" label={t('tabs.details')} pressed={data.panel === 'about'} onPress={() => tell('panel', data.panel === 'about' ? null : 'about')} />
        <Tool icon="more" label={t('more')} expanded={isOpen} onPress={() => setOpen(!isOpen)} />
      </div>
      {isOpen ? <Choices anchor={bar} label={t('more')} items={items} onChoose={choose} onClose={() => setOpen(false)} /> : null}
    </header>
  )
}
