import { useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import type { Sent } from '../shared/types.ts'
import type { DraftBox } from './useDraft.ts'
import type { Writing } from './writing.ts'

type Uses = { box: DraftBox; teller: Teller; refresh: () => Promise<void> | void; onSent: (answer: Sent) => void }

const PAUSE = 5000

export function useSending({ box, teller, refresh, onSent }: Uses): (at: Date | null) => Promise<boolean> {
  const t = useT()
  const failed = async (typed: Writing, files: string[], drive: string[]) => {
    if (box.latest.current) {
      const input = box.written(typed, drive)
      while ((await teller.ask('post', post('/drafts'), input, { files })) === null) await new Promise((done) => setTimeout(done, PAUSE))
      teller.say(fill(t('sent.not'), { subject: typed.subject || t('subject.none') }))
      await refresh()
      return
    }
    box.put(typed)
    box.redraw()
    box.setState('dirty')
  }
  return async (at) => {
    const typed = box.latest.current
    if (!typed) return false
    const saving = box.running.current
    box.put(null)
    teller.say(t('sending'))
    const saved = saving ? await saving : false
    const last = saved && box.stored.current ? box.merged(typed, box.stored.current) : typed
    const [files, drive] = [box.files.current, box.drive.current]
    const answer = await teller.ask<Sent>('post', post('/send'), { ...box.written(last, drive), send_at: at?.toISOString() ?? null }, { files })
    if (answer === null) {
      await failed(last, files, drive)
      return false
    }
    onSent(answer)
    await refresh()
    return true
  }
}
