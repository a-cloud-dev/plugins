import { Select, Stack, Text, TextField } from '@a-cloud/ui'
import { useText } from './model.ts'
import { callOf, type WebCall } from './rules.ts'

const METHODS = ['POST', 'PUT', 'PATCH', 'GET', 'DELETE']
const WITHOUT_BODY = ['GET', 'DELETE']

export function RuleWeb({ argument, servers, onChange }: { argument: string; servers: string[]; onChange: (argument: string) => void }) {
  const t = useText()
  const call = callOf(argument)
  const set = (changes: Partial<WebCall>) => onChange(JSON.stringify({ ...call, ...changes }))
  const known = call.to === '' || servers.includes(call.to) ? servers : [...servers, call.to]
  if (known.length === 0) return <Text tone="muted">{t('prj.code.web.none')}</Text>
  const isPlain = WITHOUT_BODY.includes(call.method)
  return (
    <Stack gap={2}>
      <Select label={t('prj.code.web.server')} value={call.to} options={[...(call.to === '' ? [{ value: '', label: '–' }] : []), ...known.map((name) => ({ value: name, label: name }))]} onChange={(to) => set({ to })} />
      <Select label={t('prj.code.web.method')} value={call.method} options={METHODS.map((name) => ({ value: name, label: name }))} onChange={(method) => set({ method })} />
      <TextField label={t('prj.code.web.path')} placeholder="/hooks/{key}" maxLength={500} value={call.path} onChange={(path) => set({ path })} />
      {isPlain ? null : <TextField label={t('prj.code.web.body')} hint={t('prj.code.web.hint')} placeholder={'{"text": "{key}: {summary}"}'} multiline maxLength={2000} value={call.body} onChange={(body) => set({ body })} />}
      <TextField label={t('prj.code.web.headers')} hint={t('prj.code.web.headersHint')} placeholder="X-Team: harbour" multiline maxLength={2000} value={call.headers} onChange={(headers) => set({ headers })} />
    </Stack>
  )
}
