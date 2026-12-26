import { AppHeader, Button, Hotkey, Page, Stack, Text, ToggleChip, useEffect, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { Gadget } from './gadget.tsx'
import type { get } from './generated.ts'
import { useText } from './model.ts'
import type { GadgetData, Names } from './types.ts'

const SHOWN_MS = 20_000
const AT_ONCE = 4

type Address = ReturnType<typeof get>
type WallboardProps = { title: string; gadgets: GadgetData[]; names: Names; here: Address; back: Address }

export function Wallboard({ title, gadgets, names, here, back }: WallboardProps) {
  const t = useText()
  const visit = useTurn()
  const [turn, setTurn] = useState(0)
  const [paused, setPaused] = useState(false)
  const total = Math.max(1, Math.ceil(gadgets.length / AT_ONCE))
  const at = turn % total
  const shown = gadgets.slice(at * AT_ONCE, (at + 1) * AT_ONCE)
  const leave = () => void visit('get', back)
  const go = (by: number) => setTurn(at + by + total)
  useEffect(() => {
    if (paused) return
    const timer = setTimeout(() => {
      if (at === total - 1) void visit('get', here)
      setTurn(turn + 1)
    }, SHOWN_MS)
    return () => clearTimeout(timer)
  }, [turn, paused, total])
  return (
    <Page title={title} width="full">
      <AppHeader title={title}>
        {total > 1 ? <Text tone="muted">{t('prj.wall.place', { at: at + 1, total })}</Text> : null}
        {total > 1 ? <Button variant="outlined" onPress={() => go(1)}>{t('prj.wall.next')}</Button> : null}
        <ToggleChip label={t('prj.wall.pause')} pressed={paused} onChange={setPaused} />
        <Button variant="outlined" onPress={leave}>{t('prj.wall.leave')}</Button>
      </AppHeader>
      <Stack gap={4} columns={shown.length > 1 ? 2 : 1}>
        {shown.map((data) => <Gadget key={data.gadget.id} data={data} names={names} />)}
      </Stack>
      <Hotkey keys="k" label={t('prj.wall.previous')} onPress={() => go(-1)} />
      <Hotkey keys="j" label={t('prj.wall.next')} onPress={() => go(1)} />
      <Hotkey keys="escape" label={t('prj.wall.leave')} onPress={leave} />
    </Page>
  )
}
