import { AppHeader, List, ListItem, Section, Stack, Text, useAct, useFormat, useT } from '@a-cloud/ui'
import { Frame } from '../shared/Frame.tsx'
import { SIGNALS_OF, type Decision } from '../shared/decisions.ts'

type ToFill = { id: number; title: string; until: string | null }
type ToDecide = { code: string; title: string; name: string; sent_at: string | null }
type Sent = { code: string; title: string; state: Decision; sent_at: string | null }
export type ForMeData = { fill: ToFill[]; decide: ToDecide[]; sent: Sent[] }

export function ForMe({ fill: open, decide, sent }: ForMeData) {
  const t = useT()
  const act = useAct()
  const { fill, when } = useFormat()
  return (
    <Frame title={t('nav.me')} at="fill" act={act}>
      <AppHeader title={t('nav.me')} />
      <Stack gap={6}>
        {decide.length === 0 ? null : (
          <Section title={t('me.decide')}>
            <List label={t('me.decide')}>
              {decide.map(({ code, title, name, sent_at }) => <ListItem key={code} title={title || t('form.untitled')} description={name || t('people.gone')} meta={sent_at === null ? undefined : when(sent_at)} to={`/a/${code}`} />)}
            </List>
          </Section>
        )}
        <Section title={t('me.fill')}>
          {open.length === 0 ? <Text tone="muted">{t('me.fill.none')}</Text> : (
            <List label={t('me.fill')}>
              {open.map(({ id, title, until }) => <ListItem key={id} title={title || t('form.untitled')} description={until === null ? '' : fill('me.until', { when: when(until, 'datetime') })} to={`/f/${id}`} />)}
            </List>
          )}
        </Section>
        {sent.length === 0 ? null : (
          <Section title={t('me.sent')}>
            <List label={t('me.sent')}>
              {sent.map(({ code, title, state, sent_at }) => <ListItem key={code} title={title || t('form.untitled')} meta={sent_at === null ? undefined : when(sent_at)} to={`/a/${code}`} trailing={state === '' ? [] : [{ kind: 'chip', label: t(`decision.${state}`), signal: SIGNALS_OF[state] }]} />)}
            </List>
          </Section>
        )}
      </Stack>
    </Frame>
  )
}
