import { Button, Callout, DateText, Dialog, Form, List, ListItem, Row, Section, Select, Stack, Text, TextField, useEffect, useState, useT } from '@a-cloud/ui'
import type { Change, Choice, Code as Coding, Repository } from './coding.ts'
import { FarForm, KeyHelp } from './Far.tsx'

type Props = { code: Coding; isOwner: boolean; onClose: () => void }

const MOST_SHOWN = 50
const CHOICES: Choice[] = ['both', 'ours', 'theirs']
const ICONS = { new: 'plus', changed: 'edit', gone: 'trash' } as const

function Clashes({ code }: { code: Coding }) {
  const t = useT()
  const [chosen, setChosen] = useState<Record<string, Choice>>({})
  const paths = code.open?.paths ?? []
  const all = Object.fromEntries(paths.map((path) => [path, chosen[path] ?? ('both' as const)]))
  return (
    <Stack gap={3}>
      <Text>{t('code.clash')}</Text>
      {paths.slice(0, MOST_SHOWN).map((path) => (
        <Select key={path} label={path} value={all[path] ?? 'both'} options={CHOICES.map((value) => ({ value, label: t(`code.${value}`) }))} onChange={(next) => setChosen((before) => ({ ...before, [path]: CHOICES.find((one) => one === next) ?? 'both' }))} />
      ))}
      {paths.length > MOST_SHOWN ? <Text tone="muted">{t('code.rest').replace('{count}', String(paths.length - MOST_SHOWN))}</Text> : null}
      <Button variant="filled" disabled={code.doing !== null} onPress={() => void code.fetch(all)}>{t(code.doing === 'fetch' ? 'code.fetching' : 'code.go')}</Button>
    </Stack>
  )
}

function Changes({ changed }: { changed: Change[] }) {
  const t = useT()
  return (
    <Section title={t('code.changed')}>
      <List label={t('code.changed')} empty={t('code.none')}>
        {changed.slice(0, MOST_SHOWN).map(({ path, what }) => (
          <ListItem key={path} title={path} leading={[{ kind: 'icon', icon: ICONS[what], label: t(`code.is.${what}`) }]} />
        ))}
      </List>
      {changed.length > MOST_SHOWN ? <Text tone="muted">{t('code.more').replace('{count}', String(changed.length - MOST_SHOWN))}</Text> : null}
    </Section>
  )
}

function Keying({ code, repository }: { code: Coding; repository: Repository }) {
  const t = useT()
  const [key, setKey] = useState('')
  return (
    <Form onSubmit={() => (void code.enter(key), setKey(''))}>
      <Stack gap={2}>
        <TextField label={t('code.key.for').replace('{server}', repository.server)} value={key} hint={t('code.key.hint')} maxLength={4000} onChange={setKey} />
        <KeyHelp page={repository.page} />
        <Button type="submit" disabled={code.doing !== null || key.trim() === ''}>{t('code.key.keep')}</Button>
      </Stack>
    </Form>
  )
}

function Linked({ code, repository, isOwner }: { code: Coding; repository: Repository; isOwner: boolean }) {
  const t = useT()
  const [message, setMessage] = useState('')
  const isBusy = code.doing !== null
  const send = () => void code.send(message).then((isDone) => isDone && setMessage(''))
  return (
    <Stack gap={3}>
      <Row align="between">
        <Button variant="text" to={repository.page}>{repository.page.replace('https://', '')}</Button>
        <Text tone="muted">{t('code.on').replace('{branch}', repository.branch)}</Text>
      </Row>
      {repository.at ? <Row><Text tone="muted">{t('code.at')}</Text><DateText value={repository.at} show="relative" /></Row> : null}
      <Button variant={repository.isFetched ? 'outlined' : 'filled'} disabled={isBusy} onPress={() => void code.fetch()}>{t(code.doing === 'fetch' ? 'code.fetching' : 'code.fetch')}</Button>
      {repository.isFetched ? <Changes changed={repository.changed} /> : <Text tone="muted">{t('code.first')}</Text>}
      {repository.hasKey ? null : <Keying code={code} repository={repository} />}
      {repository.isFetched && repository.changed.length > 0 && repository.hasKey ? (
        <Form onSubmit={send}>
          <Stack gap={2}>
            <TextField label={t('code.message')} value={message} placeholder={t('code.message.like')} required maxLength={2000} onChange={setMessage} />
            <Button type="submit" variant="filled" disabled={isBusy || message.trim() === ''}>{t(code.doing === 'send' ? 'code.sending' : 'code.send')}</Button>
          </Stack>
        </Form>
      ) : null}
      <Row>
        {repository.hasKey ? <Button variant="text" disabled={isBusy} onPress={() => void code.enter('')}>{t('code.key.drop')}</Button> : null}
        {isOwner ? <Button variant="text" disabled={isBusy} onPress={() => void code.unlink()}>{t('code.unlink')}</Button> : null}
      </Row>
    </Stack>
  )
}

export function Code({ code, isOwner, onClose }: Props) {
  const t = useT()
  const { repository } = code
  useEffect(() => void code.load(), [])
  const body = () => {
    if (code.open) return <Clashes code={code} />
    if (repository) return <Linked code={code} repository={repository} isOwner={isOwner} />
    if (repository === undefined) return null
    return isOwner ? <FarForm label={t('code.link')} about={t('code.about')} wrong={code.wrong} isBusy={code.doing !== null} onLink={(far) => void code.link(far)} /> : <Text>{t('code.owner')}</Text>
  }
  return (
    <Dialog title={t('code')} open onClose={onClose}>
      <Stack gap={3}>
        {code.done ? <Callout tone="success"><Text>{code.done}</Text></Callout> : null}
        {code.wrong && (repository || !isOwner) ? <Callout tone="danger"><Text>{code.wrong}</Text></Callout> : null}
        {body()}
      </Stack>
    </Dialog>
  )
}
