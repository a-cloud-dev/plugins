import { useEffect, useShared } from '@a-cloud/ui'

export function useAim(): { isListed: boolean; aim: () => void } {
  const [isListed] = useShared<boolean>('search.listed', false)
  const [, setAimed] = useShared<number>('search.aimed', 0)
  return { isListed, aim: () => setAimed((before) => before + 1) }
}

export function useAimed(): number {
  const [, setListed] = useShared<boolean>('search.listed', false)
  const [aimed, setAimed] = useShared<number>('search.aimed', 0)
  useEffect(() => {
    setListed(true)
    return () => {
      setListed(false)
      setAimed(0)
    }
  }, [])
  return aimed
}
