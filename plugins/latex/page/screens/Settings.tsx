import { Button, Dialog, Select, Stack, Switch, Text, useNarrow, useT } from '@a-cloud/ui'
import type { Told } from './Bar.tsx'

type Way = 'auto' | 'draft' | 'halt' | 'check' | 'spelling' | 'vim'
type Props = { main: string; program: string; texts: string[]; told: Told; mayWrite: boolean; onClose: () => void; onSet: (wanted: { main?: string; program?: string }) => void; onRun: (id: string) => void; onLetters: (size: string) => void; isTemplate?: boolean; onOffer?: (on: boolean) => void }

const WAYS: Way[] = ['auto', 'draft', 'halt', 'check', 'spelling', 'vim']
const SIZES = ['80', '90', '100', '115', '130', '150', '175']

export function Settings({ main, program, texts, told, mayWrite, onClose, onSet, onRun, onLetters, isTemplate = false, onOffer }: Props) {
  const t = useT()
  const isNarrow = useNarrow()
  const mains = texts.filter((path) => path.endsWith('.tex') || path === main).slice(0, 500)
  return (
    <Dialog title={t('settings')} open onClose={onClose}>
      <Stack gap={3}>
        {mayWrite ? (
          <>
            <Select label={t('settings.main')} value={main} options={mains.map((path) => ({ value: path, label: path }))} onChange={(next) => onSet({ main: next })} />
            <Select label={t('settings.program')} value={program} options={['pdftex', 'xetex'].map((value) => ({ value, label: t(`program.${value}`) }))} onChange={(next) => onSet({ program: next })} />
          </>
        ) : null}
        {WAYS.filter((way) => way !== 'vim' || !isNarrow).map((way) => (
          <Switch key={way} label={t(`bar.${way}`)} checked={told[way]} onChange={() => onRun(way)} />
        ))}
        <Select label={t('settings.letters')} value={String(told.letters)} options={SIZES.map((size, at) => ({ value: String(at), label: `${size} %` }))} onChange={onLetters} />
        {onOffer ? (
          <Stack gap={1}>
            <Switch label={t('template.offer')} checked={isTemplate} onChange={onOffer} />
            <Text tone="muted">{t('template.about')}</Text>
          </Stack>
        ) : null}
        <Button variant="outlined" onPress={() => (onRun('fresh'), onClose())}>{t('bar.fresh')}</Button>
      </Stack>
    </Dialog>
  )
}
