import { useText } from './model.ts'
import { Key } from './key.tsx'
import { useWalk } from './walk.ts'

type CursorProps = { keys: readonly string[]; selected?: string; onOpen: (key: string) => void }

export function Cursor({ keys, selected, onOpen }: CursorProps) {
  const t = useText()
  useWalk(keys)
  const step = (by: number) => {
    const at = selected === undefined ? -1 : keys.indexOf(selected)
    const key = keys[Math.min(Math.max(at + by, 0), keys.length - 1)]
    if (key) onOpen(key)
  }
  return (
    <>
      <Key keys="j" label={t('prj.list.next')} onPress={() => step(1)} />
      <Key keys="k" label={t('prj.list.previous')} onPress={() => step(-1)} />
    </>
  )
}
