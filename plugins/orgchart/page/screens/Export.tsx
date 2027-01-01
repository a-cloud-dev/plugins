import { Button, Callout, Empty, FileLink, Hotkey, Menu, ProgressBar, Row, Section, Select, Stack, Surface, Text, useEffect, useFormat, useMemo, useNarrow, useRef, useState, useSurface, useT, type Json } from '@a-cloud/ui'
import { Kept } from '../parts/Kept.tsx'
import { SeatField } from '../parts/SeatField.tsx'
import type { Chart } from '../shared/chart.ts'
import { Frame } from '../shared/Frame.tsx'
import { useOutput, type Kind, type Output } from '../shared/output.ts'
import { partsOf } from '../shared/parts.ts'
import type { Export as ExportData } from '../shared/types.ts'
import { useWhole } from '../shared/whole.ts'

type Wish = { from: number; levels: number; size: string; turned: boolean; one: boolean }
type Told = { type: string; data: Json }

const KINDS: Kind[] = ['pdf', 'png', 'csv']
const MOST_LEVELS = 6
const isKind = (id: string): id is Kind => KINDS.some((kind) => kind === id)
const isPages = (data: Json): data is { count: number; isTiny: boolean } => typeof data === 'object' && data !== null && 'count' in data
const isMade = (data: Json): data is { kind: string; file: string } => typeof data === 'object' && data !== null && 'file' in data

function Choices({ wish, onChange }: { wish: Wish; onChange: (wish: Wish) => void }) {
  const t = useT()
  const isPhone = useNarrow()
  const { many } = useFormat()
  const levels = Array.from({ length: MOST_LEVELS }, (_, at) => ({ value: String(at + 1), label: many('export.levels.some', at + 1) }))
  const what = (
    <Row gap={3}>
      <Select label={t('export.levels')} value={String(wish.levels)} options={[{ value: '0', label: t('export.levels.all') }, ...levels]} onChange={(id) => onChange({ ...wish, levels: Number(id) })} />
      <Select label={t('export.pages')} value={wish.one ? 'one' : 'several'} options={['several', 'one'].map((value) => ({ value, label: t(`export.pages.${value}`) }))} onChange={(id) => onChange({ ...wish, one: id === 'one' })} />
    </Row>
  )
  const paper = (
    <Row gap={3}>
      <Select label={t('export.size')} value={wish.size} options={['A4', 'A3'].map((value) => ({ value, label: value }))} onChange={(size) => onChange({ ...wish, size })} />
      <Select label={t('export.turned')} value={wish.turned ? 'across' : 'upright'} options={['across', 'upright'].map((value) => ({ value, label: t(`export.${value}`) }))} onChange={(id) => onChange({ ...wish, turned: id === 'across' })} />
    </Row>
  )
  return isPhone ? (
    <>
      {what}
      {paper}
    </>
  ) : (
    <Row gap={3}>
      {what}
      {paper}
    </Row>
  )
}

function Doings({ output, isMade, onPrint }: { output: Output; isMade: boolean; onPrint: () => void }) {
  const t = useT()
  const items = KINDS.map((id) => ({ id, label: t(`export.${id}`) }))
  const choose = (then: (kind: Kind) => void) => (id: string) => {
    if (isKind(id) && !output.busy) then(id)
  }
  return (
    <>
      <Row gap={2} wrap>
        <Button variant="filled" onPress={onPrint}>
          {t('export.print')}
        </Button>
        <Menu label={t('export.save')} items={items} onChoose={choose(output.save)} />
        <Menu label={t('export.keep')} items={items} onChoose={choose((kind) => output.keep(kind))} />
        {output.busy ? <Text tone="muted">{t('export.making')}</Text> : null}
      </Row>
      {output.late && isMade ? <FileLink label={t('export.ready')} file="made" variant="filled" /> : null}
    </>
  )
}

function useSheets(text: string, surface: ReturnType<typeof useSurface>, output: Output) {
  const [pages, setPages] = useState({ count: 0, isTiny: false })
  const [turn, setTurn] = useState(0)
  const stamp = useRef(0)
  useEffect(() => {
    if (turn === 0) return
    stamp.current += 1
    for (const part of partsOf(text, stamp.current)) surface.send('part', part)
  }, [text, turn])
  const hear = ({ type, data }: Told) => {
    if (type === 'ready') setTurn((count) => count + 1)
    else if (type === 'pages' && isPages(data)) setPages(data)
    else if (type === 'made' && isMade(data)) output.made(data.kind, data.file)
    else if (type === 'failed' && typeof data === 'string') output.failed(data)
  }
  return { pages, hear }
}

function Making({ frame, chart, text, from, kept, made }: Omit<ExportData, 'columns'> & { chart: Chart; text: string }) {
  const t = useT()
  const { many, when } = useFormat()
  const surface = useSurface()
  const output = useOutput(frame.id, surface)
  const { pages, hear } = useSheets(text, surface, output)
  const [wish, setWish] = useState<Wish>({ from: from !== null && chart.byId.has(from) ? from : 0, levels: 0, size: 'A4', turned: true, one: false })
  const print = () => surface.send('print')
  const day = when(frame.today, 'date')
  const texts = { open: t('open'), goesOn: t('paper.goes.on'), from: t('paper.from'), page: t('paper.page'), part: t('paper.part') }
  const data = useMemo(() => ({ texts, title: frame.name, day, wish }), [texts.open, frame.name, day, wish])
  return (
    <Stack gap={4}>
      <Section title={t('export')} hint={t('export.hint')}>
        <Stack gap={3}>
          <SeatField label={t('export.from')} hint={t('export.from.hint')} chart={chart} value={wish.from} onChange={(seat) => setWish({ ...wish, from: seat })} />
          <Choices wish={wish} onChange={setWish} />
          <Doings output={output} isMade={made} onPrint={print} />
        </Stack>
      </Section>
      <Section title={pages.count === 0 ? t('export.preview') : many('export.count', pages.count)}>
        {pages.isTiny ? <Callout tone="warning" title={t('export.tiny')} /> : null}
        <Surface name="paper" label={t('export.preview')} height="content" data={data} surface={surface} onMessage={hear} />
      </Section>
      <Hotkey keys="mod+p" label={t('export.print')} onPress={print} />
      <Kept output={output} kept={kept} />
    </Stack>
  )
}

export function Export({ columns, ...rest }: ExportData) {
  const t = useT()
  const { chart, text, isReady, share } = useWhole(rest.frame.id, columns)
  return (
    <Frame frame={rest.frame} at="export" readable>
      {columns.total === 0 ? <Empty icon="people" title={t('empty.title')} body={t('export.empty')} /> : !isReady ? <ProgressBar label={t('loading')} value={share} /> : <Making {...rest} chart={chart} text={text} />}
    </Frame>
  )
}
