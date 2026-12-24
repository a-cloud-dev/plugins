import { Button, Callout, ProgressBar, Section, Surface, Text, useEffect, useState, useSurface, useT } from '@a-cloud/ui'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { count, fill } from '../shared/format.ts'
import { inParcels, onPaper, parted } from '../shared/paper.ts'
import { withQuery } from '../shared/paths.ts'
import type { Fields, FrameData, Query } from '../shared/types.ts'

export type PrintData = { frame: FrameData; query: Query; ids: number[] }
type Portion = { people: Fields[]; pages: number; total: number }

const MOST_PAGES = 50
const PAGE = 100
const HEIGHT = 640

export function Print({ frame, query, ids }: PrintData) {
  const t = useT()
  const act = useAct()
  const sheet = useSurface()
  const [loaded, setLoaded] = useState({ people: 0, total: ids.length, portions: 0, pages: 1 })
  const [stopped, stop] = useState(false)
  const [parts] = useState(() => parted(ids, PAGE))
  const { q, label, book, view } = query
  const here = withQuery('/print', { q, label, book, view, ids: ids.join(',') })
  const at = loaded.portions
  const ready = at >= loaded.pages
  const load = async () => {
    const path = parts.length > 0 ? withQuery('/print/cards', { ids: parts[at]?.join(',') }) : withQuery('/print/cards', { q, label, book, view, page: at })
    const found = await act.ask<Portion | null>(path, null, true)
    if (found === null) return stop(true)
    for (const parcel of inParcels(found.people.map((fields) => onPaper(t, fields)))) sheet.send('people', parcel)
    const pages = parts.length > 0 ? parts.length : Math.min(found.pages, MOST_PAGES)
    setLoaded({ people: loaded.people + found.people.length, total: parts.length > 0 ? ids.length : found.total, portions: at + 1, pages })
  }
  useEffect(() => {
    if (!ready && !stopped) void load()
  }, [at, stopped])
  const isCut = parts.length === 0 && loaded.total > MOST_PAGES * PAGE
  const print = (
    <Button variant="filled" disabled={!ready || loaded.people === 0} onPress={() => sheet.send('print', null)}>
      {t('print')}
    </Button>
  )
  return (
    <Frame title={t('print')} frame={frame} at="person" act={act} here={here} quiet actions={print}>
      {isCut ? (
        <Callout>
          <Text>{fill(t('print.most'), { n: count(t, MOST_PAGES * PAGE) })}</Text>
        </Callout>
      ) : null}
      {stopped ? (
        <Section title={t('print.stopped')}>
          <Button onPress={() => stop(false)}>{t('print.again')}</Button>
        </Section>
      ) : null}
      {ready || stopped ? null : <ProgressBar label={fill(t('print.running'), { n: count(t, loaded.people), total: count(t, loaded.total) })} value={at / loaded.pages} />}
      {ready && loaded.people === 0 ? <Text tone="muted">{t('print.nothing')}</Text> : null}
      <Surface name="paper" label={t('print.sheet')} surface={sheet} height={HEIGHT} data={{ notes: t('field.notes') }} />
    </Frame>
  )
}
