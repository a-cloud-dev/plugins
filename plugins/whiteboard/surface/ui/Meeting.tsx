import { useEffect, useState } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { leftOf, spent, type Clock } from '../tools/meeting.ts'
import type { Session } from '../tools/session.ts'
import { SignButton } from './Button.tsx'
import { Sign } from './Sign.tsx'

const shown = (seconds: number): string => `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`

function Ticking({ clock, session, writes }: { clock: Clock; session: Session; writes: boolean }) {
  const say = useWords()
  const [now, setNow] = useState(Date.now())
  const { meeting } = session
  useEffect(() => {
    setNow(Date.now())
    const timer = setInterval(() => setNow(Date.now()), 250)
    return () => clearInterval(timer)
  }, [clock])
  const left = leftOf(clock, now)
  const isOver = left === 0
  return (
    <div className={isOver ? 'tray clock over' : 'tray clock'} role="group" aria-label={say(['Timer', 'Timer'])}>
      <Sign name="timer" />
      <span role="timer">{isOver ? say(['Time is up', 'Die Zeit ist um']) : shown(left)}</span>
      <span className="unseen" role="status">{isOver ? say(['Time is up', 'Die Zeit ist um']) : left === 60 ? say(['One minute left', 'Noch eine Minute']) : ''}</span>
      {writes && !isOver ? <SignButton words={clock.runs ? ['Pause', 'Anhalten'] : ['Go on', 'Weiter']} sign={clock.runs ? 'pause' : 'play'} onPress={() => meeting.time(left, !clock.runs)} /> : null}
      {writes ? (
        <button type="button" className="ac-button ac-text" aria-label={say(['One minute more', 'Eine Minute mehr'])} onClick={() => meeting.time(left + 60, clock.runs || isOver)}>
          +1
        </button>
      ) : null}
      {writes ? <SignButton words={['Remove the timer', 'Timer entfernen']} sign="close" onPress={() => meeting.stop()} /> : null}
    </div>
  )
}

export function MeetingBar({ session }: { session: Session }) {
  const say = useWords()
  const { meeting, editor } = session
  const { voting, clock } = useStore(meeting.store, (state) => state)
  const writes = useStore(editor.store, (state) => state.writes)
  if (!voting && !clock) return null
  const left = voting ? voting.each - spent(voting) : 0
  const question = voting?.question === '' ? say(['Voting', 'Abstimmung']) : voting?.question
  return (
    <div className="meeting">
      {clock ? <Ticking clock={clock} session={session} writes={writes} /> : null}
      {voting ? (
        <div className="tray ballot" role="group" aria-label={say(['Voting', 'Abstimmung'])}>
          <p>
            <b>{question}</b>
            <span role="status">{voting.isOpen ? say([left === 0 ? 'All your votes are given' : `${left} of ${voting.each} votes left`, left === 0 ? 'Alle deine Stimmen sind vergeben' : `Noch ${left} von ${voting.each} Stimmen`]) : say([`${voting.people} ${voting.people === 1 ? 'person' : 'people'} voted`, `${voting.people} ${voting.people === 1 ? 'Person hat' : 'Personen haben'} abgestimmt`])}</span>
          </p>
          {voting.isOpen && writes ? (
            <button type="button" className="ac-button ac-filled" onClick={() => meeting.end()}>
              {say(['End and show', 'Beenden und zeigen'])}
            </button>
          ) : null}
          {voting.isOpen ? null : <SignButton words={['Hide the result', 'Ergebnis ausblenden']} sign="close" onPress={() => meeting.hide()} />}
        </div>
      ) : null}
    </div>
  )
}
