import { Button, Row, Text, useRemember, useShared, useT, useVisit } from '@a-cloud/ui'
import { fill, short } from './format.ts'
import type { Fields } from './types.ts'

export type Written = { title: string; version: string; before: Fields; fields: Fields; photo: string | null }
type All = Record<string, Written>

const NONE: All = {}
const MOST_REMEMBERED = 40_000

export function useWritten(place: string) {
  const [all, setAll] = useShared<All>('unsaved', NONE)
  const [remembered, remember] = useRemember<string>('', 'unsaved')
  const earlier = remembered === '' ? undefined : (JSON.parse(remembered) as Written & { place: string })
  const held = (all as All)[place] ?? (earlier?.place === place ? earlier : undefined)
  const keep = (written: Written) => {
    setAll((before) => ({ ...(before as All), [place]: written }))
    const text = JSON.stringify({ ...written, photo: null, place })
    remember(text.length > MOST_REMEMBERED ? '' : text)
  }
  const forget = () => {
    setAll((before) => Object.fromEntries(Object.entries(before as All).filter(([key]) => key !== place)))
    remember('')
  }
  return { held, keep, forget }
}

export function Unsaved({ here }: { here: string }) {
  const t = useT()
  const visit = useVisit()
  const [all, setAll] = useShared<All>('unsaved', NONE)
  const [place, written] = Object.entries(all as All).findLast(([key]) => key !== here) ?? []
  if (place === undefined || written === undefined) return null
  const discard = () => setAll((before) => Object.fromEntries(Object.entries(before as All).filter(([key]) => key !== place)))
  return (
    <Row gap={2} wrap>
      <Text tone="muted">{fill(t('unsaved'), { name: short(written.title, 300) || t('nameless') })}</Text>
      <Button variant="text" onPress={() => void visit('get', place)}>
        {t('unsaved.go')}
      </Button>
      <Button variant="text" onPress={discard}>
        {t('unsaved.discard')}
      </Button>
    </Row>
  )
}
