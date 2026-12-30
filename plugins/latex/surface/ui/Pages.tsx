import { useEffect } from 'react'
import { hasBeside, writingPlace } from '../core/beside.ts'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import { View } from '../pdf/View.tsx'
import { useAround } from './around.ts'
import type { Filing } from './filing.ts'

const ALONE: Words = ['This works while the text of this project is open in another window of yours.', 'Das geht, solange der Text dieses Projekts in einem anderen Fenster von dir offen ist.']
export const PACKAGE: Words = ['This place comes from a package, not from your text.', 'Diese Stelle kommt aus einem Paket, nicht aus deinem Text.']

export function Pages({ filing }: { filing: Filing }) {
  const { work, runner, tell } = useAround()
  const say = useWords()
  const { isReady } = useStore(work.seen)
  const { isBusy } = useStore(runner.state)
  useEffect(() => work.surface.onMessage(({ type, data }) => {
    if (type === 'run' && data === 'typeset') void runner.run()
    if (type === 'run' && data === 'stop') runner.stop()
  }), [work, runner])
  useEffect(() => void (isReady && work.room.presence(null)), [work, isReady])
  const show = () => {
    const place = writingPlace(work)
    if (place) void runner.show(place)
    else tell(say(ALONE))
  }
  const press = async (page: number, x: number, y: number) => {
    if (!hasBeside(work)) return tell(say(ALONE))
    const place = await runner.place(page, x, y)
    if (place) work.room.signal(place)
    else tell(say(PACKAGE))
  }
  return (
    <div className="alone" aria-busy={isBusy}>
      <View onDownload={() => void filing.pdf()} onShow={show} onPlace={(page, x, y) => void press(page, x, y)} />
    </div>
  )
}
