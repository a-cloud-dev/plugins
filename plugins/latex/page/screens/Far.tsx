import { Button, Callout, Form, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import type { Far } from './coding.ts'

type Props = { label: string; about: string; wrong: string; isBusy: boolean; onLink: (far: Far) => void }

const KEYS: [string, string][] = [
  ['github.com', 'https://github.com/settings/personal-access-tokens/new'],
  ['gitlab.com', 'https://gitlab.com/-/user_settings/personal_access_tokens'],
]

export function KeyHelp({ page }: { page: string }) {
  const t = useT()
  const known = KEYS.find(([server]) => page.includes(server))
  return (
    <Stack gap={1}>
      <Text tone="muted">{t(known?.[0] === 'github.com' ? 'code.key.github' : known ? 'code.key.gitlab' : 'code.key.other')}</Text>
      {known ? <Button variant="text" to={known[1]}>{t('code.key.make')}</Button> : null}
    </Stack>
  )
}

export function FarForm({ label, about, wrong, isBusy, onLink }: Props) {
  const t = useT()
  const [far, setFar] = useState<Far>({ page: '', branch: '', key: '' })
  const set = (part: Partial<Far>) => setFar((before) => ({ ...before, ...part }))
  return (
    <Form onSubmit={() => onLink(far)}>
      <Stack gap={3}>
        <Text>{about}</Text>
        <TextField label={t('code.page')} value={far.page} placeholder="https://github.com/harbour/thesis" required autoFocus maxLength={500} onChange={(page) => set({ page })} />
        <TextField label={t('code.branch')} value={far.branch} hint={t('code.branch.hint')} maxLength={200} onChange={(branch) => set({ branch })} />
        <TextField label={t('code.key')} value={far.key} hint={t('code.key.hint')} maxLength={4000} onChange={(key) => set({ key })} />
        <KeyHelp page={far.page} />
        {wrong ? <Callout tone="danger"><Text>{wrong}</Text></Callout> : null}
        <Button type="submit" variant="filled" disabled={isBusy || far.page.trim() === ''}>{isBusy ? t('code.busy') : label}</Button>
      </Stack>
    </Form>
  )
}
