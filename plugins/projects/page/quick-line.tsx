import { Form, IconButton, Row, TextField, useCall, useState } from '@a-cloud/ui'
import { useRefusal, useTurn } from './act.ts'
import { post } from './generated.ts'
import { useText, usualType } from './model.ts'
import type { Config, ProjectView } from './types.ts'

type Place = { sprintId?: number | undefined; statusId?: number | undefined; startDate?: string | null; dueDate?: string | null }

type QuickLineProps = { project: ProjectView; config: Config; where: string; place: Place; back: `/${string}`; onClose: () => void }

export function useQuickIssue(project: ProjectView, config: Config, back: `/${string}`) {
  const call = useCall()
  const refusal = useRefusal()
  const visit = useTurn()
  return async (summary: string, place: Place): Promise<string> => {
    const kind = usualType(config.types)
    if (kind === undefined) return ''
    const { errors } = await call('post', post(`/${project.key}/issues`), { issue: { typeId: kind.id, summary, ...place } })
    const first = refusal(errors)
    if (first === undefined) void visit('get', back)
    return first ?? ''
  }
}

export function QuickLine({ project, config, where, place, back, onClose }: QuickLineProps) {
  const t = useText()
  const create = useQuickIssue(project, config, back)
  const [summary, setSummary] = useState('')
  const [error, setError] = useState('')
  const submit = async () => {
    const wanted = summary.trim()
    if (wanted === '') return
    setSummary('')
    const refused = await create(wanted, place)
    setError(refused)
    if (refused !== '') setSummary(wanted)
  }
  const label = t('prj.quick.label', { where })
  return (
    <Form error={error} onSubmit={() => void submit()}>
      <Row gap={2}>
        <TextField label={label} autoFocus maxLength={255} value={summary} onChange={setSummary} />
        <IconButton icon="close" label={t('prj.quick.close')} onPress={onClose} />
      </Row>
    </Form>
  )
}
