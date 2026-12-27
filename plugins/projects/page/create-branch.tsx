import { Button, Dialog, Form, IconButton, Row, Select, Text, TextField, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { Buttons } from './ask.tsx'
import { post } from './generated.ts'
import { useText } from './model.ts'
import type { CodePlace } from './types.ts'

type Props = { issue: number; places: CodePlace[]; name: string; back: string; onClose: () => void }

function CreateBranch({ issue, places, name: first, back, onClose }: Props) {
  const t = useText()
  const { act, error } = useAct()
  const [kind, setKind] = useState(places[0]?.kind ?? '')
  const [name, setName] = useState(first)
  const [from, setFrom] = useState('')
  const [isBusy, setBusy] = useState(false)
  const submit = async () => {
    setBusy(true)
    const isMade = await act('post', post(`/issues/${issue}/branch`), { kind, name, from, back })
    setBusy(false)
    if (isMade) onClose()
  }
  const options = places.map((place) => ({ value: place.kind, label: place.page.replace(/^https:\/\//, '') }))
  return (
    <Dialog title={t('prj.code.newBranch')} open onClose={onClose}>
      <Form error={error} onSubmit={() => void submit()}>
        {places.length > 1 ? <Select label={t('prj.code.repository')} value={kind} options={options} onChange={setKind} /> : <Text tone="muted">{options[0]?.label ?? ''}</Text>}
        <TextField label={t('prj.code.branch')} required autoFocus maxLength={200} value={name} onChange={setName} />
        <TextField label={t('prj.code.from')} maxLength={200} value={from} hint={t('prj.code.fromHint')} onChange={setFrom} />
        <Buttons label={t('prj.create')} disabled={isBusy || name.trim() === ''} onClose={onClose} />
      </Form>
    </Dialog>
  )
}

function branchPage({ kind, page }: CodePlace, name: string): `https://${string}` | undefined {
  if (!page.startsWith('https://')) return undefined
  const address = page as `https://${string}`
  return kind === 'gitlab' ? `${address}/-/branches/new?branch_name=${encodeURIComponent(name)}` : `${address}/branches`
}

export function NewBranch({ issue, places, name, back }: Omit<Props, 'onClose'>) {
  const t = useText()
  const [isOpen, setOpen] = useState(false)
  const ready = places.filter(({ creates }) => creates)
  const pages = places.filter(({ creates }) => !creates).flatMap((place) => branchPage(place, name) ?? [])
  if (ready.length + pages.length === 0) return null
  return (
    <Row wrap>
      {ready.length === 0 ? null : <Button variant="outlined" onPress={() => setOpen(true)}>{t('prj.code.newBranch')}</Button>}
      {pages.map((page) => <Button key={page} variant="outlined" to={page}>{t('prj.code.newBranch')}</Button>)}
      <IconButton icon="copy" label={t('prj.code.branchName')} copy={name} />
      {isOpen ? <CreateBranch issue={issue} places={ready} name={name} back={back} onClose={() => setOpen(false)} /> : null}
    </Row>
  )
}
