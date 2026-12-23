import { Button, Empty, Section, useT } from '@a-cloud/ui'
import { post, type Unreads as Data } from '../generated.ts'
import { useAct } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { Hits } from '../shared/Hits.tsx'
import { pathOf } from '../shared/rooms.ts'

export function Unreads({ frame, unread }: Data) {
  const t = useT()
  const act = useAct()
  const rooms = [...new Set(unread.map((hit) => hit.message.room))].map((id) => ({ id, hits: unread.filter((hit) => hit.message.room === id) }))
  const last = (hits: Data['unread']) => ({ room: hits[0]?.message.room, event: hits.at(-1)?.message.id })
  const read = (marks: object[]) => void act.run(post('/seen'), { marks })
  return (
    <Frame title={t('nav.unreads')} frame={frame} at="unreads" act={act}>
      {rooms.length === 0 ? (
        <Empty icon="check" title={t('unreads.empty')} body={t('unreads.about')} />
      ) : (
        <Button onPress={() => read(rooms.map((room) => last(room.hits)))}>{t('unreads.all')}</Button>
      )}
      {rooms.map(({ id, hits }) => {
        const [first] = hits
        const name = first?.room_name || t('room.nameless')
        return (
          <Section key={id} title={first?.direct ? name : `# ${name}`} actions={[{ id: 'read', label: t('unreads.read') }, { id: 'open', label: t('open') }]} onAction={(what) => (what === 'read' ? read([last(hits)]) : act.go(pathOf(id)))}>
            <Hits hits={hits} label={name} withRoom={false} />
          </Section>
        )
      })}
    </Frame>
  )
}
