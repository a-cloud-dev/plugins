import { Button, Callout, Dialog, List, ListItem, Properties, Property, Section, Stack, Text, useCall, useState } from '@a-cloud/ui'
import { useRefusal } from './act.ts'
import { post, remove } from './generated.ts'
import { dateTime, useText } from './model.ts'
import type { SettingsProps } from './settings.tsx'
import { useSure } from './sure.tsx'
import type { CodeSource } from './types.ts'

const KINDS = ['git', 'gitlab'] as const
type Kind = (typeof KINDS)[number]
type Opened = { kind: Kind; url: string; secret: string }

export function CodeSources({ project, sources, send, refresh }: SettingsProps) {
  const t = useText()
  const call = useCall()
  const refusal = useRefusal()
  const { ask, question } = useSure()
  const [opened, setOpened] = useState<Opened | null>(null)
  const [error, setError] = useState('')
  const open = async (kind: Kind) => {
    const { data, errors } = await call('post', post(`/${project.key}/sources`), { kind })
    const first = refusal(errors) ?? ''
    setError(first)
    if (first === '') setOpened({ kind, ...(data as { url: string; secret: string }) })
  }
  const close = (kind: Kind) => ask({ title: `${t('prj.code.close')}: ${t(`prj.code.${kind}`)}`, body: t('prj.code.sureBody'), label: t('prj.code.close'), run: () => void send('delete', remove(`/${project.key}/sources/${kind}`)) })
  const shut = () => {
    setOpened(null)
    refresh()
  }
  const state = (source: CodeSource | undefined) => {
    if (source === undefined) return t('prj.code.connect')
    const heard = source.heardAt === null ? t('prj.code.waiting') : t('prj.code.heard', { when: dateTime(source.heardAt, t) })
    return [source.repository, heard].filter(Boolean).join(' · ')
  }
  return (
    <Section title={t('prj.code.title')} hint={t('prj.code.hint')}>
      {error === '' ? null : <Callout tone="danger">{error}</Callout>}
      <List label={t('prj.code.title')}>
        {KINDS.map((kind) => {
          const source = sources.find((one) => one.kind === kind)
          const name = t(`prj.code.${kind}`)
          return (
            <ListItem
              key={kind}
              title={name}
              description={state(source)}
              trailing={source ? [{ kind: 'chip', label: t('prj.code.connected'), signal: source.heardAt === null ? 'amber' : 'green' }] : undefined}
              actions={source ? [{ id: 'open', icon: 'link', label: `${t('prj.code.renew')}: ${name}` }, { id: 'close', icon: 'trash', label: `${t('prj.code.close')}: ${name}`, danger: true }] : [{ id: 'open', icon: 'plus', label: `${t('prj.code.connect')}: ${name}` }]}
              onAction={(id) => (id === 'close' ? close(kind) : void open(kind))}
              onPress={source ? undefined : () => void open(kind)}
            />
          )
        })}
      </List>
      <Dialog title={opened ? t(`prj.code.${opened.kind}`) : t('prj.code.title')} open={opened !== null} onClose={shut}>
        {opened ? (
          <Stack gap={4}>
            <Text>{t(`prj.code.steps.${opened.kind}`)}</Text>
            <Properties label={t('prj.code.title')}>
              <Property label={t('prj.code.address')} copy={opened.url}><Text>{opened.url}</Text></Property>
              <Property label={t('prj.code.secret')} copy={opened.secret}><Text>{opened.secret}</Text></Property>
            </Properties>
            <Callout>{t('prj.code.once')}</Callout>
            <Button variant="filled" onPress={shut}>{t('prj.code.finished')}</Button>
          </Stack>
        ) : null}
      </Dialog>
      {question}
    </Section>
  )
}
