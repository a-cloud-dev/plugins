import { Banner, Button, Callout, Image, ProgressBar, Row, Stack, Text, TitleField, useEffect, useFormat, useLocale, useState, useT } from '@a-cloud/ui'
import type { Shown } from '../shared/node.ts'
import type { Dress, Head, Item } from '../shared/types.ts'
import { useWords } from '../shared/said.ts'
import { filledIn, partsOf, walk } from './flow.ts'
import { Question } from './Question.tsx'
import type { Values } from './value.ts'
import { canonicalAll, useWrong } from './words.ts'

type Props = {
  head: Head
  brand: Dress | null
  items: Item[]
  values: Values
  at: number
  mixing: number
  full: string[]
  wrong: Record<string, string>
  returned: number
  progress: boolean
  busy: boolean
  sendWords: string
  told?: Shown
  onValues: (values: Values) => void
  onAt: (at: number) => void
  onSend: (values: Values) => void
}

export function Cover({ head, brand }: { head: Head; brand: Dress | null }) {
  if (head.picture !== null) return <Banner file={`picture-${head.picture}`} alt="" position={head.position} />
  if (brand?.picture) return <Banner file={`brand-${brand.id}-picture`} alt="" position={50} />
  const colour = head.colour || (brand?.colour ?? '')
  return colour === '' ? null : <Banner colour={colour} />
}

export function Logo({ head, brand }: { head: Head; brand: Dress | null }) {
  const file = head.logo !== null ? `picture-${head.logo}` : brand?.logo ? `brand-${brand.id}-logo` : ''
  return file === '' ? null : <Row><Image file={file} alt="" /></Row>
}

export function Closing({ brand }: { brand: Dress | null }) {
  return brand === null || brand.closing === '' ? null : <Text tone="muted" size="small">{brand.closing}</Text>
}

function Opening({ head, brand, told, needs }: { head: Head; brand: Dress | null; told: Shown; needs: boolean }) {
  const t = useT()
  return (
    <Stack gap={3}>
      <Logo head={head} brand={brand} />
      <TitleField label={t('form.title')} value={head.title || t('form.untitled')} readOnly />
      {head.intro === '' ? null : <Text>{head.intro}</Text>}
      {told}
      {needs ? <Text tone="muted" size="small">{t('ask.star')}</Text> : null}
    </Stack>
  )
}

export function Filling({ head, brand, items, values, at, mixing, full, wrong, returned, progress, busy, sendWords, told, onValues, onAt, onSend }: Props) {
  const t = useT()
  const { fill } = useFormat()
  const locale = useLocale()
  const check = useWrong()
  const [found, setFound] = useState<Record<string, string>>({})
  const wordsOf = useWords()
  const spoken = canonicalAll(items, values, locale)
  const walked = walk(items, spoken)
  const now = Math.min(at, walked.length - 1)
  const part = walked[now] ?? { section: null, items: [] }
  const isLast = now === walked.length - 1
  const count = partsOf(items).length
  const say = (text: string) => filledIn(text, items, spoken, wordsOf)
  const shown = { ...wrong, ...found }
  const isWrong = part.items.some(({ id }) => shown[id] !== undefined)
  useEffect(() => {
    const first = walked.findIndex((one) => one.items.some(({ id }) => wrong[id] !== undefined))
    if (returned > 0 && first >= 0) onAt(first)
  }, [returned])
  const change = (id: string, value: Values[string]) => {
    setFound(({ [id]: _, ...rest }) => rest)
    onValues({ ...values, [id]: value })
  }
  const go = () => {
    const problems = check(part.items, values)
    setFound(problems)
    if (Object.keys(problems).length > 0) return
    if (isLast) onSend(canonicalAll(walked.flatMap((one) => one.items), values, locale))
    else onAt(now + 1)
  }
  return (
    <Stack gap={6}>
      <Cover head={head} brand={brand} />
      {now === 0 ? <Opening head={head} brand={brand} told={told} needs={items.some(({ needed }) => needed)} /> : null}
      {progress && count > 1 ? <ProgressBar value={now / count} label={fill('ask.page', { n: now + 1 })} /> : null}
      {part.section === null ? null : (
        <Stack gap={2}>
          <Text size="large">{say(part.section.title) || t('ask.section')}</Text>
          {part.section.hint === '' ? null : <Text>{say(part.section.hint)}</Text>}
        </Stack>
      )}
      {part.items.map((item) => (
        <Question key={item.id} item={item} value={values[item.id]} wrong={shown[item.id]} mixing={mixing} full={full} say={say} onChange={(value) => change(item.id, value)} />
      ))}
      {isWrong ? <Callout tone="danger">{t('ask.look')}</Callout> : null}
      <Row gap={2}>
        {now > 0 ? <Button variant="outlined" onPress={() => onAt(now - 1)}>{t('ask.back')}</Button> : null}
        <Button variant="filled" disabled={busy} onPress={go}>{isLast ? sendWords : t('ask.next')}</Button>
      </Row>
      <Closing brand={brand} />
    </Stack>
  )
}
