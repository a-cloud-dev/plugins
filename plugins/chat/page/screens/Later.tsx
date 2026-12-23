import { Button, Dialog, Empty, Form, List, ListItem, Row, Tabs, TextField, useState, useT } from '@a-cloud/ui'
import { post, remove, type Later as Data, type SavedLine } from '../generated.ts'
import { Reminding } from '../room/Wishes.tsx'
import { newKey, useAct, type Act } from '../shared/act.ts'
import { whenOf } from '../shared/clock.ts'
import { Frame } from '../shared/Frame.tsx'
import { plainOf } from '../shared/plain.ts'
import { pathOf, titleOf } from '../shared/rooms.ts'

const STATES = ['open', 'archived', 'done'] as const

function NewReminder({ act, onClose }: { act: Act; onClose: () => void }) {
  const t = useT()
  const [text, setText] = useState('')
  const [timing, setTiming] = useState(false)
  const set = async (at: string) => {
    if (await act.run(post('/reminders'), { text, at, key: newKey() }, t('remind.set').replace('{when}', whenOf(at, t('locale'))))) onClose()
  }
  if (timing) return <Reminding onChoose={(at) => void set(at)} onClose={() => setTiming(false)} />
  return (
    <Dialog title={t('remind.new')} open onClose={onClose}>
      <Form label={t('remind.new')} onSubmit={() => setTiming(true)}>
        <TextField label={t('remind.about')} value={text} onChange={setText} maxLength={200} autoFocus required />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={text.trim() === ''}>{t('remind.when')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}

export function Later({ frame, state, saved }: Data) {
  const t = useT()
  const act = useAct()
  const [asking, ask] = useState<SavedLine | 'new' | null>(null)
  const actions = state === 'open'
    ? [{ id: 'done', icon: 'check' as const, label: t('later.finish') }, { id: 'remind', icon: 'clock' as const, label: t('remind.do') }, { id: 'archived', icon: 'folder' as const, label: t('later.archive') }, { id: 'drop', icon: 'trash' as const, label: t('later.drop'), danger: true }]
    : [{ id: 'open', icon: 'bookmark' as const, label: t('later.back') }, { id: 'drop', icon: 'trash' as const, label: t('later.drop'), danger: true }]
  const choose = (line: SavedLine, id: string) => {
    if (id === 'remind') ask(line)
    else if (id === 'drop') void act.drop(remove(`/later/${line.id}`))
    else void act.run(post(`/later/${line.id}`), { state: id })
  }
  const placeOf = (line: SavedLine) => {
    const room = frame.rooms.find((one) => one.id === line.room)
    return room ? titleOf(room, t('room.nameless')) : line.room_name
  }
  const aboutOf = (line: SavedLine) => [line.by, placeOf(line), line.remind_at ? `${t('remind.at')} ${whenOf(line.remind_at, t('locale'))}` : ''].filter((part) => part !== '').join(' · ')
  return (
    <Frame title={t('nav.later')} frame={frame} at="activity" act={act}>
      <Row align="between" gap={2}>
        <Tabs label={t('nav.later')} active={state} items={STATES.map((id) => ({ id, label: t(`later.${id}`), to: id === 'open' ? '/later' : `/later?state=${id}` }))} />
        <Button onPress={() => ask('new')}>{t('remind.new')}</Button>
      </Row>
      {saved.length === 0 ? (
        <Empty icon="bookmark" title={t(`later.none.${state === 'archived' || state === 'done' ? state : 'open'}`)} body={t('later.about')} />
      ) : (
        <List label={t('nav.later')}>
          {saved.map((line) => (
            <ListItem
              key={line.id}
              title={plainOf(line.words) || t('message.deleted')}
              description={aboutOf(line) || undefined}
              struck={state === 'done'}
              leading={[line.room === '' ? { kind: 'icon', icon: 'clock', label: t('remind.at') } : { kind: 'avatar', name: line.by }]}
              trailing={line.due ? [{ kind: 'tag', label: t('later.due'), signal: 'red', strong: true }] : undefined}
              to={line.room === '' ? undefined : pathOf(line.room, { at: line.event })}
              actions={actions}
              onAction={(id) => choose(line, id)}
            />
          ))}
        </List>
      )}
      {asking === 'new' ? <NewReminder act={act} onClose={() => ask(null)} /> : null}
      {asking !== null && asking !== 'new' ? (
        <Reminding
          onClose={() => ask(null)}
          onChoose={(at) => {
            ask(null)
            void act.run(post(`/later/${asking.id}`), { at }, t('remind.set').replace('{when}', whenOf(at, t('locale'))))
          }}
        />
      ) : null}
    </Frame>
  )
}
