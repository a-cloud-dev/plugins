import { Checkbox, Section, Select, Stack, useState, useT } from '@a-cloud/ui'
import { put } from '../generated.ts'
import { fill } from '../shared/format.ts'
import type { Prefs } from '../shared/types.ts'
import type { TabProps } from './tab.ts'

const SECONDS = ['5', '10', '20', '30', '60']

export function GeneralTab({ view, teller, here }: TabProps) {
  const t = useT()
  const [prefs, setPrefs] = useState<Prefs>(view.frame.prefs)
  const change = (changes: Partial<Prefs>) => {
    const next = { ...prefs, ...changes }
    setPrefs(next)
    void teller.run('put', put('/prefs'), next, here, t('saved')).then((done) => (done ? undefined : setPrefs(prefs)))
  }
  return (
    <>
      <Section title={t('pref.reading')}>
        <Stack gap={3}>
          <Select label={t('pref.pane')} value={prefs.pane} options={['none', 'right'].map((value) => ({ value, label: t(`pref.pane.${value}`) }))} onChange={(pane) => change({ pane })} />
          <Select label={t('pref.after')} value={prefs.after} options={['list', 'next'].map((value) => ({ value, label: t(`pref.after.${value}`) }))} onChange={(after) => change({ after })} />
          <Checkbox label={t('pref.previews')} checked={prefs.previews} onChange={(previews) => change({ previews })} />
        </Stack>
      </Section>
      <Section title={t('pref.writing')}>
        <Stack gap={3}>
          <Select label={t('pref.undo')} value={String(prefs.undo_seconds)} options={SECONDS.map((value) => ({ value, label: fill(t('seconds'), { n: value }) }))} onChange={(seconds) => change({ undo_seconds: Number(seconds) })} />
          <Checkbox label={t('pref.all')} checked={prefs.reply_all} onChange={(on) => change({ reply_all: on })} />
        </Stack>
      </Section>
    </>
  )
}
