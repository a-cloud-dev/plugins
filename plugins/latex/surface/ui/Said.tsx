import { useEffect, useState } from 'react'
import { mayRemark } from '../core/given.ts'
import { partsOf } from '../core/mentions.ts'
import type { Remark } from '../core/remarks.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { colourOf } from '../editor/others.ts'
import { useAround } from './around.ts'
import { Composer } from './Composer.tsx'
import { Key } from './Key.tsx'

function when(at: string, locale: string): string {
  const time = new Date(at)
  if (Number.isNaN(time.getTime())) return ''
  const isToday = time.toDateString() === new Date().toDateString()
  return time.toLocaleString(locale, isToday ? { hour: 'numeric', minute: '2-digit' } : { day: 'numeric', month: 'short' })
}

export function Said({ remark, isFirst = false }: { remark: Remark; isFirst?: boolean }) {
  const { work } = useAround()
  const say = useWords()
  const { me, role } = useStore(work.seen)
  const readers = useStore(work.readers.found)
  const hasName = remark.body.includes('@')
  useEffect(() => void (hasName && mayRemark({ role }) && work.readers.ask()), [hasName, role, work])
  const [isChanging, setChanging] = useState(false)
  const isOwn = remark.author === me && mayRemark({ role })
  const isOpen = remark.state === 'open'
  const save = async (body: string) => {
    const isDone = await work.talk.rewrite(remark, body)
    if (isDone) setChanging(false)
    return isDone
  }
  return (
    <article className="said" style={{ borderColor: colourOf(remark.author) }}>
      <header>
        <div className="writer">
          <strong>{remark.name}</strong>
          <time dateTime={remark.at}>{when(remark.at, work.surface.theme.locale)}</time>
        </div>
        {isFirst && remark.kind === 'comment' && mayRemark({ role }) ? (
          <Key icon={isOpen ? 'accept' : 'undo'} words={isOpen ? ['Resolve', 'Erledigen'] : ['Open again', 'Wieder öffnen']} onPress={() => void work.talk.close(remark, isOpen ? 'resolved' : 'open')} />
        ) : null}
        {isOwn ? <Key icon="edit" words={['Edit', 'Bearbeiten']} pressed={isChanging} onPress={() => setChanging(!isChanging)} /> : null}
        {isOwn || role === 'owner' ? <Key icon="trash" words={['Delete', 'Löschen']} onPress={() => void work.talk.remove(remark)} /> : null}
      </header>
      {isChanging ? <Composer label={['Save', 'Speichern']} body={remark.body} isFirst onSend={save} onDrop={() => setChanging(false)} /> : remark.body ? <p>{partsOf(remark.body, readers).map(({ words, isName }, at) => (isName ? <strong key={at}>{words}</strong> : words))}</p> : null}
    </article>
  )
}
