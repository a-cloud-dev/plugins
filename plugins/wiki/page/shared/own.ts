import { useRef, useState } from '@a-cloud/ui'
import type { Act } from './act.ts'
import { useDraft } from './draft.ts'
import type { EditData, Writing } from './editing.ts'
import { useWrite } from './visits.ts'

const STILL_HERE = 1000

export function useOwn({ id, me, draft }: EditData, act: Act, onAgain: () => void): Writing {
  const visit = useWrite()
  const text = useDraft(id, me, draft)
  const [conflict, setConflict] = useState(draft.base < draft.version)
  const sending = useRef(false)
  const send = async (onto: number, summary = '', notify = true) => {
    if (sending.current) return
    sending.current = true
    const errors = await visit('post', `/pages/${id}/publish`, { title: text.title, doc: text.doc, expected: onto, summary, quiet: !notify }, { files: text.stop() })
    sending.current = false
    const { version, ...other } = errors
    if (version !== undefined) setConflict(true)
    const [failure] = Object.values(other)
    if (failure !== undefined) act.say(failure)
    if (Object.keys(errors).length > 0) text.resume()
    else setTimeout(text.resume, STILL_HERE)
  }
  const discard = async () => {
    text.stop()
    if (!(await act.run('delete', `/pages/${id}/draft`))) text.resume()
  }
  const take = async () => {
    text.stop()
    const errors = await visit('get', `/pages/${id}/edit`)
    if (Object.keys(errors).length > 0) text.resume()
    else onAgain()
  }
  return {
    ...text,
    editor: undefined,
    locked: false,
    conflict,
    save: () => text.flush(),
    complete: () => text.flush(),
    keepMine: () => void text.flush(true),
    takeOther: () => void take(),
    publish: (summary, notify) => send(draft.base, summary, notify),
    overwrite: () => send(draft.version),
    discard,
    enter: () => undefined,
  }
}
