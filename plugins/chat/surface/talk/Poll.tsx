import { useState } from 'react'
import { useLink, useRun } from './context.ts'
import { Icon } from './icons.tsx'
import type { MessageView } from './link.ts'

type View = NonNullable<MessageView['poll']>

export const chosenAfter = ({ choices, many }: Pick<View, 'choices' | 'many'>, at: number): number[] => {
  const mine = choices.flatMap((choice, index) => (choice.mine ? [index] : []))
  if (mine.includes(at)) return mine.filter((index) => index !== at)
  return many ? [...mine, at] : [at]
}

export const partOf = (count: number, people: number): number => (people === 0 ? 0 : Math.round((count / people) * 100))

export function Poll({ message, poll }: { message: MessageView; poll: View }) {
  const { t, data } = useLink()
  const run = useRun()
  const [isBusy, setBusy] = useState(false)
  const at = `/c/${message.room}`
  const isShut = poll.closed || !data.canSend
  const vote = async (index: number) => {
    setBusy(true)
    await run(`${at}/vote`, { event: message.id, chosen: chosenAfter(poll, index) })
    setBusy(false)
  }
  const told = [t(poll.people === 1 ? 'poll.one' : 'poll.people').replace('{count}', String(poll.people)), poll.many && !poll.closed ? t('poll.several') : '', t(poll.named ? 'poll.open' : 'poll.secret'), poll.closed ? t('poll.closed') : '']
  return (
    <div className="poll" role="group" aria-label={`${t('poll.is')}: ${poll.question}`}>
      <p className="asked"><Icon name="poll" /> {poll.question}</p>
      {poll.choices.map((choice, index) => {
        const part = partOf(choice.count, poll.people)
        return (
          <div key={choice.text}>
            <button type="button" className="option" role={poll.many ? 'checkbox' : 'radio'} aria-checked={choice.mine} aria-disabled={isShut || isBusy} title={choice.names.join(', ') || undefined} onClick={() => (isShut || isBusy ? undefined : void vote(index))}>
              <i style={{ width: `${part}%` }} />
              <span className="mark">{choice.mine ? <Icon name="check" /> : null}</span>
              <span className="text">{choice.text}</span>
              <b>{choice.count}</b>
            </button>
            {choice.names.length === 0 ? null : <p className="voters">{choice.names.join(', ')}</p>}
          </div>
        )
      })}
      <p className="quiet small">{told.filter(Boolean).join(' · ')}{message.mine && !poll.closed ? <button type="button" className="link" onClick={() => void run(`${at}/poll/close`, { event: message.id })}>{t('poll.close')}</button> : null}</p>
    </div>
  )
}
