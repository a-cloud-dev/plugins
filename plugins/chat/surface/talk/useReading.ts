import { useEffect, useRef, useState } from 'react'
import { freshFrom, isSaid } from '../../page/shared/feed.ts'
import { useLink } from './context.ts'

function useVisible(): boolean {
  const [isVisible, setVisible] = useState(!document.hidden)
  useEffect(() => {
    const changed = () => setVisible(!document.hidden)
    document.addEventListener('visibilitychange', changed)
    return () => document.removeEventListener('visibilitychange', changed)
  }, [])
  return isVisible
}

export function useReading() {
  const { data, call } = useLink()
  const { messages, readUpTo, flagged, unread, latest, newer, thread } = data
  const isVisible = useVisible()
  const [line, setLine] = useState(() => freshFrom(messages, readUpTo, flagged, unread))
  const [held, setHeld] = useState(false)
  const sent = useRef<string | null>(null)
  const own = messages.findLast((message) => message.mine && isSaid(message))?.id
  const answered = useRef(own)
  useEffect(() => {
    if (answered.current === own) return
    answered.current = own
    setHeld(false)
    setLine(null)
  }, [own])
  const seen = `/c/${data.room}/seen`
  useEffect(() => {
    if (held || newer !== null || latest === null || (unread === 0 && flagged === null)) return
    if (!isVisible) return setLine((before) => before ?? freshFrom(messages, readUpTo, flagged, unread))
    if (sent.current === latest) return
    sent.current = latest
    void call(seen, { event: latest })
  }, [latest, unread, flagged, newer, held, isVisible])
  const answers = thread?.messages[0]?.replies ?? 0
  const end = thread?.messages.at(-1)?.id
  useEffect(() => {
    if (thread && end !== undefined && isVisible) void call(seen, { event: end, root: thread.root, replies: answers })
  }, [thread?.root, answers, isVisible])
  return {
    line,
    hold: (event: string) => {
      setHeld(true)
      setLine(event)
    },
    readAll: () => {
      setHeld(false)
      setLine(null)
      if (latest !== null) void call(seen, { event: latest })
    },
  }
}
