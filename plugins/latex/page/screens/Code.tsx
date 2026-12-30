import { Button, Callout, DateText, Dialog, Diff, Form, List, ListItem, Row, Section, Select, Stack, Text, TextField, useEffect, useState, useT } from '@a-cloud/ui'
import type { Change, Choice, Code as Coding, Inside, Repository } from './coding.ts'
import { FarForm, KeyHelp } from './Far.tsx'

type Props = { code: Coding; isOwner: boolean; onClose: () => void }

const MOST_SHOWN = 50
const CHOICES: Choice[] = ['both', 'ours', 'theirs']
const ICONS = { new: 'plus', changed: 'edit', gone: 'trash' } as const

function Clashes({ code }: { code: Coding }) {
  const t = useT()
  const [chosen, setChosen] = useState<Record<string, Choice>>({})
  const gone = code.open?.gone ?? []
  const paths = [...(code.open?.paths ?? []), ...gone]
  const usual = (path: string): Choice => chosen[path] ?? (gone.includes(path) ? 'ours' : 'both')
  const all = Object.fromEntries(paths.map((path) => [path, usual(path)]))
  const choices = (path: string) => (gone.includes(path) ? [{ value: 'ours', label: t('code.ours') }, { value: 'theirs', label: t('code.gone.too') }] : CHOICES.map((value) => ({ value, label: t(`code.${value}`) })))
  return (
    <Stack gap={3}>
      <Text>{t('code.clash')}</Text>
      {paths.slice(0, MOST_SHOWN).map((path) => (
        <Select key={path} label={gone.includes(path) ? `${path} · ${t('code.gone.there')}` : path} value={usual(path)} options={choices(path)} onChange={(next) => setChosen((before) => ({ ...before, [path]: CHOICES.find((one) => one === next) ?? 'ours' }))} />
      ))}
      {paths.length > MOST_SHOWN ? <Text tone="muted">{t('code.rest').replace('{count}', String(paths.length - MOST_SHOWN))}</Text> : null}
      <Button variant="filled" disabled={code.doing !== null} onPress={() => void code.fetch(all)}>{t(code.doing === 'fetch' ? 'code.fetching' : 'code.go')}</Button>
    </Stack>
  )
}

function Look({ inside, path }: { inside: Inside; path: string }) {
  const t = useT()
  if (!inside.isText) return <Text tone="muted">{t('code.no.text')}</Text>
  return (
    <Stack gap={2}>
      <Diff label={path} before={inside.before} after={inside.after} />
      {inside.isCut ? <Text tone="muted">{t('code.cut')}</Text> : null}
    </Stack>
  )
}

function Changes({ code, changed, title }: { code: Coding; changed: Change[]; title: string }) {
  const t = useT()
  const [isAll, setIsAll] = useState(false)
  const [open, setOpen] = useState<{ path: string; mark: string; inside: Inside } | null>(null)
  const isStill = open !== null && changed.some(({ path, mark }) => path === open.path && mark === open.mark)
  const look = async ({ path, mark }: Change) => {
    const inside = await code.inside(path)
    if (inside) setOpen({ path, mark, inside })
  }
  if (isStill) {
    return (
      <Section title={open.path}>
        <Look inside={open.inside} path={open.path} />
        <Button variant="text" onPress={() => setOpen(null)}>{t('code.back')}</Button>
      </Section>
    )
  }
  return (
    <Section title={title}>
      <List label={title} empty={t('code.none')}>
        {(isAll ? changed : changed.slice(0, MOST_SHOWN)).map(({ path, what, mark }) => (
          <ListItem key={path} onPress={() => void look({ path, what, mark })} title={path} meta={t(`code.is.${what}`)} leading={[{ kind: 'icon', icon: ICONS[what], label: t(`code.is.${what}`) }]} />
        ))}
      </List>
      {changed.length > MOST_SHOWN && !isAll ? <Button variant="text" onPress={() => setIsAll(true)}>{t('code.all').replace('{count}', String(changed.length))}</Button> : null}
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
  const inBranch = (text: 'code.goes' | 'code.send.to' | 'code.on') => t(text).replace('{branch}', repository.branch)
  const send = () => void code.send(message).then((isDone) => isDone && setMessage(''))
  return (
    <Stack gap={3}>
      <Row align="between">
        <Button variant="text" to={repository.page}>{repository.page.replace('https://', '')}</Button>
        <Text tone="muted">{inBranch('code.on')}</Text>
      </Row>
      {repository.at ? <Row><Text tone="muted">{t('code.at')}</Text><DateText value={repository.at} show="relative" /></Row> : null}
      <Button variant={repository.isFetched ? 'outlined' : 'filled'} disabled={isBusy} onPress={() => void code.fetch()}>{t(code.doing === 'fetch' ? 'code.fetching' : 'code.fetch')}</Button>
      {repository.isFetched ? <Changes code={code} changed={repository.changed} title={repository.hasKey && repository.changed.length > 0 ? inBranch('code.goes') : t('code.changed')} /> : <Text tone="muted">{t('code.first')}</Text>}
      {repository.hasKey ? null : <Keying code={code} repository={repository} />}
      {repository.isFetched && repository.changed.length > 0 && repository.hasKey ? (
        <Form onSubmit={send}>
          <Stack gap={2}>
            <TextField label={t('code.message')} value={message} placeholder={t('code.message.like')} required maxLength={2000} onChange={setMessage} />
            <Button type="submit" variant="filled" disabled={isBusy || message.trim() === ''}>{code.doing === 'send' ? t('code.sending') : inBranch('code.send.to')}</Button>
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
