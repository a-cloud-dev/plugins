import { useCallback, useEffect, useRef, useState } from 'react'
import type { WordSession } from './session.ts'

type Sentence = { text: string; lang: string | null; anchor: unknown; focus: unknown }
export type Aloud = { state: 'off' | 'reading' | 'paused' | 'silent'; rate: number }

const SILENT_MS = 4000

export const canSpeak = (): boolean => typeof speechSynthesis !== 'undefined' && typeof SpeechSynthesisUtterance !== 'undefined'

export function useAloud(session: WordSession) {
  const [aloud, setAloud] = useState<Aloud>({ state: 'off', rate: 1 })
  const queue = useRef<{ list: readonly Sentence[]; at: number; turn: number; rate: number }>({ list: [], at: 0, turn: 0, rate: 1 })
  const stop = useCallback(() => {
    queue.current.turn += 1
    if (canSpeak()) speechSynthesis.cancel()
    setAloud((held) => ({ ...held, state: 'off' }))
  }, [])
  useEffect(() => stop, [stop])
  const say = useCallback(
    (at: number) => {
      const held = queue.current
      held.turn += 1
      const { turn } = held
      speechSynthesis.cancel()
      const sentence = held.list[at]
      if (!sentence) return stop()
      held.at = at
      const spoken = new SpeechSynthesisUtterance(sentence.text)
      spoken.lang = sentence.lang ?? document.documentElement.lang
      spoken.rate = held.rate
      const silent = setTimeout(() => queue.current.turn === turn && setAloud({ rate: held.rate, state: 'silent' }), SILENT_MS)
      spoken.onstart = () => clearTimeout(silent)
      spoken.onend = () => {
        clearTimeout(silent)
        if (queue.current.turn === turn) say(at + 1)
      }
      void session.run('select.range', { anchor: sentence.anchor, focus: sentence.focus })
      speechSynthesis.speak(spoken)
      setAloud({ rate: held.rate, state: 'reading' })
    },
    [session, stop],
  )
  const start = async () => {
    if (aloud.state !== 'off') return stop()
    queue.current.list = (await session.ask<Sentence[]>('surface.sentences')) ?? []
    say(0)
  }
  const pause = () => {
    const paused = aloud.state === 'paused'
    if (paused) speechSynthesis.resume()
    else speechSynthesis.pause()
    setAloud({ ...aloud, state: paused ? 'reading' : 'paused' })
  }
  const step = (by: number) => say(Math.max(0, queue.current.at + by))
  const pace = (rate: number) => {
    queue.current.rate = rate
    say(queue.current.at)
  }
  return { aloud, start, stop, pause, step, pace }
}

export type Speaker = ReturnType<typeof useAloud>
