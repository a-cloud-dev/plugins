import { Text, useCall, useEffect, useState } from '@a-cloud/ui'
import { get } from './generated.ts'
import { usePlural } from './model.ts'

const PAUSE_MS = 400

export function RuleFits({ projectKey, query }: { projectKey: string; query: string }) {
  const plural = usePlural()
  const call = useCall()
  const [total, setTotal] = useState<number | null>(null)
  useEffect(() => {
    let isCurrent = true
    const count = async () => {
      const { data } = await call('get', get(`/${projectKey}/fitting?q=${encodeURIComponent(query)}` as `/${string}/fitting`))
      if (isCurrent) setTotal((data as { total: number } | undefined)?.total ?? null)
    }
    const waiting = setTimeout(() => void count(), PAUSE_MS)
    return () => {
      isCurrent = false
      clearTimeout(waiting)
    }
  }, [projectKey, query])
  return total === null ? null : <Text tone="muted" size="small">{plural('prj.rule.fits', total)}</Text>
}
