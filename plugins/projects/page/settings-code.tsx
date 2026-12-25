import { Callout, List, Section, Text, useState } from '@a-cloud/ui'
import { useOneCall, useRefusal } from './act.ts'
import { ListItem } from './fitting.tsx'
import { post, remove } from './generated.ts'
import { dateTime, useText } from './model.ts'
import type { SettingsProps } from './settings.tsx'
import { OpenedAddress } from './opened-address.tsx'
import { useSure } from './sure.tsx'
import type { CodeSource } from './types.ts'

const KINDS = ['git', 'gitlab'] as const
type Kind = (typeof KINDS)[number]
type Opened = { kind: Kind; url: string; secret: string }

export function CodeSources({ project, sources, send, refresh }: SettingsProps) {
  const t = useText()
  const call = useOneCall()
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
  const keyless = sources.filter(({ heardAt, creates }) => heardAt !== null && !creates).map(({ repository }) => repository)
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
      {keyless.length === 0 ? null : <Text tone="muted">{t('prj.code.noKey', { names: keyless.join(', ') })}</Text>}
      {opened ? <OpenedAddress title={t(`prj.code.${opened.kind}`)} steps={t(`prj.code.steps.${opened.kind}`)} opened={opened} onClose={shut} /> : null}
      {question}
    </Section>
  )
}
