import { Hotkey } from '@a-cloud/ui'
import { nextKey } from './board-model.ts'
import { useText } from './model.ts'

type CursorProps = { keys: readonly string[]; selected?: string; onOpen: (key: string) => void }

export function Cursor({ keys, selected, onOpen }: CursorProps) {
  const t = useText()
  const step = (by: number) => {
    const at = selected === undefined ? -1 : keys.indexOf(selected)
    const key = keys[Math.min(Math.max(at + by, 0), keys.length - 1)]
    if (key) onOpen(key)
  }
  return (
    <>
      <Hotkey keys="j" label={t('prj.list.next')} onPress={() => step(1)} />
      <Hotkey keys="k" label={t('prj.list.previous')} onPress={() => step(-1)} />
    </>
  )
}
