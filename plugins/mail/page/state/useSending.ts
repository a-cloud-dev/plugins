import { useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { fill, soon } from '../shared/format.ts'
import type { Sent } from '../shared/types.ts'
import type { DraftBox } from './useDraft.ts'
import type { Writing } from './writing.ts'

type Uses = { box: DraftBox; teller: Teller; refresh: () => Promise<void>; resume: (draft: string) => Promise<void> }

const PAUSE = 5000

export function useSending({ box, teller, refresh, resume }: Uses): (at: Date | null) => Promise<boolean> {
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
  const offer = (answer: Sent) => {
    const back = async () => {
      const found = await teller.ask<{ draft: string }>('post', post('/cancel'), { submission: answer.submission })
      if (found === null) return false
      await resume(found.draft)
      await refresh()
      return true
    }
    const words = answer.scheduled ? fill(t('sent.later'), { when: soon(t, answer.send_at) }) : t('sent')
    const seconds = Math.max(answer.undo_seconds - 1, 1)
    teller.offer({ words, run: back, seconds: answer.scheduled ? 10 : seconds, until: answer.scheduled ? new Date(answer.send_at).getTime() : Date.now() + seconds * 1000 })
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
    offer(answer)
    await refresh()
    return true
  }
}
