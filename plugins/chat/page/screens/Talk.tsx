import { Button, Callout, Empty, Row, Text, useNarrow, useState, useT, useVisit } from '@a-cloud/ui'
import { post, type CallLine, type Frame as FrameData, type NoticeLine, type RoomHead, type Talk as Data } from '../generated.ts'
import { Files } from '../files/Files.tsx'
import { Area, type Relay } from '../room/Area.tsx'
import { Details } from '../room/Details.tsx'
import { Head } from '../room/Head.tsx'
import { Wishes, type Wished } from '../room/Wishes.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { Frame, type Pressed, type Round } from '../shared/Frame.tsx'
import { searchPath } from '../shared/finding.ts'
import { areaOf, type Rail } from '../shared/rail.ts'
import { calledOf, pathOf, titleOf } from '../shared/rooms.ts'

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

function Welcome({ onKey }: { onKey: (does: string) => void }) {
  const t = useT()
  return (
    <Empty icon="comment" title={t('welcome.title')} body={t('welcome.about')}>
      <Button variant="filled" onPress={() => onKey('message')}>{t('message.new')}</Button>
      <Button onPress={() => onKey('team')}>{t('team.new')}</Button>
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

const freshOf = (wished: Wished, data: Data | null): Wished => {
  if (wished === null || data === null) return wished
  const all = [...data.messages, ...(data.thread?.messages ?? []), ...(data.files?.messages ?? [])]
  return { ...wished, message: all.find((one) => one.id === wished.message.id) ?? wished.message }
}

const PANELS = new Set(['members', 'pins', 'about'])

export function Desk({ frame, area, data, notices = null, calls = null }: { frame: FrameData; area: Rail['area']; data: Data | null; notices?: NoticeLine[] | null; calls?: CallLine[] | null }) {
  const t = useT()
  const visit = useVisit()
  const act = useAct()
  const [wished, wish] = useState<Wished>(null)
  const [pressed, press] = useState<Pressed>(null)
  const [relayedBefore, relay] = useState<Relay>(null)
  const isNarrow = useNarrow()
  const place = calls ? 'calls' : notices ? 'activity' : area
  const title = t(`nav.${place}`)
  const named = data ? calledOf(data.room, frame.name, t) : title
  if (data?.room.invited) return <Frame title={title} tabTitle={named} frame={frame} at={area} room={data.room.id} act={act}><Invited data={data} act={act} /></Frame>
  const close = () => (data ? void visit('get', pathOf(data.room.id, { at: data.at, thread: data.thread?.root, list: data.list }), undefined, { background: true }) : undefined)
  const onKey = (does: string, value?: string) => press({ does, value, count: (pressed?.count ?? 0) + 1 })
  const here = (words: string) => (data?.room.encrypted ? relayed('seek') : data ? act.go(searchPath(`in:"${data.room.name}" ${words}`)) : undefined)
  const isPhone = isNarrow && data !== null && !data.resting
  const [station, setStation] = useState('')
  const relayed = (does: string) => (does === 'focusWriting' && data?.files ? act.go(pathOf(data.room.id)) : relay({ does, count: (relayedBefore?.count ?? 0) + 1 }))
  const both = { frame, area, notices, calls, act, onWish: wish, onKey, relay: relayedBefore, onRelay: relayed, onStation: setStation }
  const canPost = !isNarrow && place === 'teams' && data?.room.posts === true && data.head.can_begin && data.files === null
  const round: Round | undefined = calls ? { label: t('calls.somebody'), icon: 'phone', onPress: () => relayed('dial') } : canPost ? { label: t('post.write'), icon: 'edit', onPress: () => relayed('focusWriting') } : undefined
  const isNew = data === null && notices === null && calls === null && area === 'chat' && frame.rooms.length === 0
  return (
    <Frame title={title} tabTitle={named} frame={frame} at={place} room={data?.room.id} act={act} pressed={pressed} main={round} writing={isPhone} find={isPhone && !data.room.encrypted ? { placeholder: t('keys.searchHere'), value: '', onSearch: here } : undefined} bare list={isNarrow ? undefined : { ...both, current: { room: data?.room.id ?? '', at: data?.at ?? null } }}>
      {data && (isPhone || !isNarrow) ? <Head data={data} frame={frame} act={act} onHere={() => here('')} station={station} onNewKey={() => relayed('newKey')} /> : null}
      {data ? <Asked head={data.head} act={act} /> : null}
      {data?.files ? <Files data={data} files={data.files} act={act} onWish={wish} onKey={onKey} /> : isNew ? <Welcome onKey={onKey} /> : <Area {...both} data={data} barred={isPhone} part={isNarrow ? 'all' : 'room'} />}
      {data?.panel && PANELS.has(data.panel) ? <Details data={data} me={frame.me} panel={data.panel} act={act} onClose={close} /> : null}
      <Wishes wished={freshOf(wished, data)} frame={frame} act={act} onClose={() => wish(null)} />
    </Frame>
  )
}

export const Talk = (data: Data) => <Desk frame={data.frame} area={areaOf(data.room)} data={data} notices={data.list === 'activity' ? data.notices : null} />

export const Home = ({ frame }: { frame: FrameData }) => <Desk frame={frame} area="chat" data={null} />
