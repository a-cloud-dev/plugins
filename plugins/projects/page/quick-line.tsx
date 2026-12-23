import { Form, IconButton, Row, TextField, useCall, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { post } from './generated.ts'
import { useText } from './model.ts'
import type { Config, ProjectView } from './types.ts'

type QuickLineProps = { project: ProjectView; config: Config; where: string; place: { sprintId?: number; statusId?: number }; back: `/${string}`; onClose: () => void }

export function QuickLine({ project, config, where, place, back, onClose }: QuickLineProps) {
  const t = useText()
  const call = useCall()
  const visit = useTurn()
  const [summary, setSummary] = useState('')
  const [error, setError] = useState('')
  const kinds = config.types.filter((type) => type.level === 1)
  const kind = kinds.find((type) => type.name === 'Task') ?? kinds[0]
  const submit = async () => {
    const wanted = summary.trim()
    if (wanted === '' || kind === undefined) return
    setSummary('')
    const { errors } = await call('post', post(`/${project.key}/issues`), { issue: { typeId: kind.id, summary: wanted, ...place } })
    const first = Object.values(errors)[0]
    if (first !== undefined) {
      setSummary(wanted)
      return setError(first)
    }
    setError('')
    void visit('get', back)
  }
  const label = t('prj.quick.label', { where })
  return (
    <Form label={label} error={error} onSubmit={() => void submit()}>
      <Row gap={2}>
        <TextField label={label} placeholder={t('prj.quick.placeholder')} autoFocus maxLength={255} value={summary} onChange={setSummary} />
        <IconButton icon="close" label={t('prj.quick.close')} onPress={onClose} />
      </Row>
    </Form>
  )
}
