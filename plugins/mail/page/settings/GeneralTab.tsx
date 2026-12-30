import { Checkbox, Properties, Property, Section, Select, Stack, Text, useState, useT } from '@a-cloud/ui'
import { put } from '../generated.ts'
import { addressTitle, fill, headline } from '../shared/format.ts'
import type { Prefs } from '../shared/types.ts'
import type { TabProps } from './tab.ts'

const CATEGORIES = ['promotions', 'social', 'updates', 'forums']
const SECONDS = ['5', '10', '20', '30', '60']

export function GeneralTab({ view, teller, here }: TabProps) {
  const t = useT()
  const [prefs, setPrefs] = useState<Prefs>(view.frame.prefs)
  const change = (changes: Partial<Prefs>) => {
    const next = { ...prefs, ...changes }
    setPrefs(next)
    void teller.run('put', put('/prefs'), next, here, t('saved')).then((done) => (done ? undefined : setPrefs(prefs)))
  }
  const flip = (name: string, on: boolean) => change({ categories: CATEGORIES.filter((one) => (one === name ? on : prefs.categories.includes(one))) })
  return (
    <>
      {view.frame.identities.length === 0 ? null : (
        <Section title={t('own.address')}>
          <Properties label={t('own.address')}>
            {view.frame.identities.map((one) => (
              <Property key={one.address} label={headline(one.name) || t('name')} copy={one.address}>
                <Text>{addressTitle(one.address)}</Text>
              </Property>
            ))}
          </Properties>
        </Section>
      )}
      <Section title={t('place.inbox')}>
        <Stack gap={3}>
          <Select label={t('pref.layout')} value={prefs.layout} options={['tabs', 'priority', 'unread', 'starred'].map((value) => ({ value, label: t(`pref.layout.${value}`) }))} onChange={(layout) => change({ layout })} />
          {prefs.layout === 'tabs' ? CATEGORIES.map((name) => <Checkbox key={name} label={t(`category.${name}`)} checked={prefs.categories.includes(name)} onChange={(on) => flip(name, on)} />) : null}
          <Select label={t('pref.density')} value={prefs.density} options={['roomy', 'normal', 'compact'].map((value) => ({ value, label: t(`pref.density.${value}`) }))} onChange={(density) => change({ density })} />
          <Select label={t('pref.notices')} value={prefs.notices} options={['main', 'all', 'none'].map((value) => ({ value, label: t(`pref.notices.${value}`) }))} onChange={(notices) => change({ notices })} />
          <Checkbox label={t('pref.reminders')} checked={prefs.reminders} onChange={(reminders) => change({ reminders })} />
        </Stack>
      </Section>
      <Section title={t('pref.reading')}>
        <Stack gap={3}>
          <Select label={t('pref.pane')} value={prefs.pane} options={['none', 'right', 'below'].map((value) => ({ value, label: t(`pref.pane.${value}`) }))} onChange={(pane) => change({ pane })} />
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
