import { useCall, useEffect, useRef, useState } from '@a-cloud/ui'
import { get, post } from '../generated.ts'

const AGAIN_MS = 5000
const MOST_TIMES = 60
const SHUT = /^failed 40[34]$/

type Now = { name: string; version: string }
type Saved = { version: string | null; conflict: boolean }
type Told = { onSaved: (kept: { outcome: string; version: string | null }) => void; onChanged: (version: string) => void }

export function useKept(file: string, name: string, version: string, { onSaved, onChanged }: Told) {
  const call = useCall()
  const known = useRef(version)
  const saving = useRef(0)
  const [title, setTitle] = useState(name)
  const [away, setAway] = useState(false)
  useEffect(() => {
    known.current = version
    setTitle(name)
  }, [version, name])
  const save = async (upload: string, held: string | null) => {
    saving.current += 1
    const { data, errors } = await call('post', post(`/edit/${file}/save`), { version: held ?? known.current }, { files: [upload] })
    saving.current -= 1
    const saved = data as Saved | undefined
    if (Object.keys(errors).length > 0 || !saved) return onSaved({ outcome: Object.values(errors).some((error) => SHUT.test(String(error))) ? 'gone' : 'failed', version: null })
    if (saved.version) known.current = saved.version
    onSaved({ outcome: saved.conflict ? 'conflict' : 'saved', version: saved.version })
  }
  const look = async () => {
    const before = known.current
    if (saving.current > 0) return
    const { data } = await call('get', get(`/edit/${file}/now`))
    const now = data as Now | undefined
    if (!now) return
    if (now.name !== title) {
      setTitle(now.name)
      void call('post', post(`/edit/${file}/seen`))
    }
    if (saving.current === 0 && known.current === before && now.version !== before) onChanged(now.version)
  }
  const latest = useRef(look)
  latest.current = look
  useEffect(() => {
    if (!away) return
    let times = 0
    const timer = setInterval(() => {
      times += 1
      if (times > MOST_TIMES) return clearInterval(timer)
      void latest.current()
    }, AGAIN_MS)
    return () => clearInterval(timer)
  }, [away])
  const now = async () => {
    const { data } = await call('get', get(`/edit/${file}/now`))
    return (data as Now | undefined)?.version ?? known.current
  }
  const keep = (held: string) => (known.current = held)
  const leave = () => setAway(true)
  const come = () => {
    if (away) void look()
    setAway(false)
  }
  return { title, save, now, keep, leave, come }
}
