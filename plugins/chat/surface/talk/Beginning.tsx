import { pathOf } from '../../page/shared/rooms.ts'
import { Composer } from './Composer.tsx'
import { useLink } from './context.ts'
import { Feed } from './Feed.tsx'
import type { Around } from './Message.tsx'

const nothing = () => undefined

function First() {
  const { t, around } = useLink()
  const learn = () => void around.dialog({ title: t('sealed.more.title'), description: t('sealed.more.about'), confirm: t('sealed.more.done'), fields: {} })
  return <p className="choose">{t('sealed.first')} <button type="button" className="link" onClick={learn}>{t('sealed.more')}</button></p>
}

export function Beginning() {
  const { data, begins, t, tell } = useLink()
  const names = begins?.names ?? []
  const around: Around = { inThread: false, plain: true, editing: null, leaving: [], chosen: null, onEdit: nothing, onQuote: nothing, onUnread: nothing, onRemove: nothing, onUndo: nothing, onPick: nothing, onThread: (root) => tell('go', pathOf(data.room, { thread: root })) }
  const placeholder = names.length === 0 ? t('people.message') : t('write.to').replace('{room}', data.title || names.join(', '))
  return (
    <section className="pane main bubbles" aria-label={t('message.new')}>
      {data.room === '' && begins?.sealed ? <First /> : data.room === '' ? <p className="choose">{t( names.length === 0 ? 'people.start' : names.length === 1 ? 'people.first' : 'people.firstGroup')}</p> : <Feed key={data.room} messages={data.messages} start={{ at: null, fresh: null }} fresh={null} pending={[]} around={around} hasOlder={data.older !== null} hasNewer={false} label={data.title} />}
      <Composer key="new" thread={null} draft={begins?.words ?? ''} quote={null} onQuote={nothing} onPending={nothing} onEditLast={nothing} placeholder={placeholder} />
    </section>
  )
}
