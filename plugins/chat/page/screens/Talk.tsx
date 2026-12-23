import { Button, Callout, Empty, RichText, Row, Text, useState, useT, useVisit } from '@a-cloud/ui'
import { post, type RoomHead, type Talk as Data } from '../generated.ts'
import { Area } from '../room/Area.tsx'
import { Details } from '../room/Details.tsx'
import { Header } from '../room/Header.tsx'
import { Address, Wishes, type Wished } from '../room/Wishes.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { Frame, type Pressed } from '../shared/Frame.tsx'
import { pathOf, titleOf } from '../shared/rooms.ts'

function Invited({ data, act }: { data: Data; act: Act }) {
  const t = useT()
  const at = `/c/${data.room.id}` as const
  const refuse = async () => {
    if (await act.run(post(`${at}/leave`))) act.go('/')
  }
  const accept = async () => {
    if (await act.run(post(`${at}/join`))) act.go(at)
  }
  return (
    <Empty icon="inbox" title={t('invite.title').replace('{room}', titleOf(data.room, t('room.nameless')))} body={data.head.topic || t('invite.about')}>
      <Button variant="filled" onPress={() => void accept()}>{t('invite.accept')}</Button>
      <Button onPress={() => void refuse()}>{t('invite.refuse')}</Button>
    </Empty>
  )
}

function Asked({ head, act }: { head: RoomHead; act: Act }) {
  const t = useT()
  const answer = (person: string, welcome: boolean) => void act.run(post(`/c/${head.id}/wishes`), { person, welcome })
  return (
    <>
      {head.wishes.map((wish) => (
        <Callout key={wish.person} tone="info">
          <Row gap={2} wrap>
            <Text>{t('wish.asked').replace('{name}', wish.name)}</Text>
            <Button variant="filled" onPress={() => answer(wish.person, true)}>{t('wish.yes')}</Button>
            <Button onPress={() => answer(wish.person, false)}>{t('wish.no')}</Button>
          </Row>
        </Callout>
      ))}
    </>
  )
}

function Bookmarks({ head }: { head: RoomHead }) {
  const t = useT()
  if (head.bookmarks.length === 0) return null
  const content = head.bookmarks.slice(0, 12).flatMap((mark, at) => [...(at === 0 ? [] : [{ type: 'text', text: '   ·   ' }]), { type: 'text', text: mark.title, marks: [{ type: 'link', attrs: { href: mark.address } }] }])
  return <RichText label={t('bookmark.all')} readOnly value={{ type: 'doc', content: [{ type: 'paragraph', content }] }} />
}

export function Talk(data: Data) {
  const t = useT()
  const visit = useVisit()
  const act = useAct()
  const { frame, room, head, panel, thread } = data
  const [wished, wish] = useState<Wished>(null)
  const [address, setAddress] = useState<string | null>(null)
  const [pressed, press] = useState<Pressed>(null)
  const title = titleOf(room, t('room.nameless'))
  if (room.invited) return <Frame title={title} frame={frame} at="room" room={room.id} act={act}><Invited data={data} act={act} /></Frame>
  const open = (next: string | null) => void visit('get', pathOf(room.id, { at: data.at, panel: next, thread: next === null ? thread?.root : null }), undefined, { background: true })
  return (
    <Frame title={title} frame={frame} at="room" room={room.id} act={act} pressed={pressed}>
      <Header frame={frame} room={room} head={head} panel={panel} pins={data.pins.length} act={act} onPanel={open} />
      <Bookmarks head={head} />
      <Asked head={head} act={act} />
      <Area data={data} act={act} onWish={wish} onLink={setAddress} onKey={(does) => press({ does, count: (pressed?.count ?? 0) + 1 })} />
      {panel ? <Details room={room} head={head} pins={data.pins} me={frame.me} panel={panel} act={act} onClose={() => open(null)} /> : null}
      <Wishes wished={wished} frame={frame} act={act} onClose={() => wish(null)} />
      {address === null ? null : <Address address={address} onClose={() => setAddress(null)} />}
    </Frame>
  )
}
