import { useEffect, useRef, useState, type ReactNode } from 'react'
import type { Session } from '../core/session.ts'
import { useWords, type Words } from '../core/words.ts'
import type { Action } from './ribbon.ts'
import { Slip, UNKNOWN } from './Slip.tsx'

export type Wrong = { word: string; lang: string; start: number }
type Props<S extends Wrong> = { session: Session; turn: unknown; run: (action: Action) => void; about?: (slip: S) => Words; onShow: (slip: S) => void; onTake: (slip: S, word: string) => Promise<unknown>; children: ReactNode }

export function Checked<S extends Wrong>({ session, turn, run, about, onShow, onTake, children }: Props<S>) {
  const say = useWords()
  const [slips, setSlips] = useState<readonly S[] | null>(null)
  const [at, setAt] = useState(0)
  const [again, setAgain] = useState(0)
  const [guesses, setGuesses] = useState<readonly string[]>([])
  useEffect(() => {
    let here = true
    void session.speller.teach(true).then(() => session.ask<S[]>('spell.slips')).then((list) => here && setSlips(list ?? []))
    return () => {
      here = false
    }
  }, [session, turn, again])
  const slip = slips?.[at]
  const show = useRef(onShow)
  show.current = onShow
  const key = slip && JSON.stringify(slip)
  useEffect(() => {
    if (!slip) return
    let here = true
    setGuesses([])
    show.current(slip)
    void session.ask<string[]>('spell.guesses', { word: slip.word, lang: slip.lang }).then((list) => here && setGuesses(list ?? []))
    return () => {
      here = false
    }
  }, [key])
  if (!slips) return null
  if (!slip) return <>{children ?? <p>{say(['No more mistakes found.', 'Keine weiteren Fehler gefunden.'])}</p>}</>
  const renew = () => setAgain((held) => held + 1)
  return (
    <>
      <Slip
        word={slip.word}
        about={about?.(slip) ?? UNKNOWN}
        guesses={guesses}
        onTake={(word) => void onTake(slip, word).then(renew)}
        onSkip={() => setAt(at + 1)}
        onIgnore={() => void session.run('spell.ignore', { word: slip.word }).then(renew)}
        onLearn={() => (run({ id: 'ui.learn', params: { word: slip.word }, words: ['Add', 'Hinzufügen'] }), renew())}
      />
      <p className="soft">{say([`${at + 1} of ${slips.length}`, `${at + 1} von ${slips.length}`])}</p>
    </>
  )
}
