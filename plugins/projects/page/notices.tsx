import { Callout, Checkbox, Dialog, Form, MultiSelectField, useCall, useEffect, useState } from '@a-cloud/ui'
import { useRefusal } from './act.ts'
import { Buttons } from './ask.tsx'
import { get, put } from './generated.ts'
import { useText } from './model.ts'
import type { Frame } from './types.ts'

const KINDS = ['assigned', 'mentioned', 'commented', 'changed', 'due', 'rule', 'approval', 'added'] as const

type Quiet = { kinds: string[]; projects: number[] }

export function Notices({ frame, onClose }: { frame: Frame; onClose: () => void }) {
  const t = useText()
  const call = useCall()
  const refusal = useRefusal()
  const [quiet, setQuiet] = useState<Quiet | null>(null)
  const [error, setError] = useState('')
  useEffect(() => {
    void call('get', get('/quiet')).then(({ data, errors }) => (data === undefined ? setError(refusal(errors) ?? '') : setQuiet(data as Quiet)))
  }, [])
  const submit = async () => {
    if (quiet === null) return
    const refused = refusal((await call('put', put('/quiet'), quiet)).errors)
    if (refused === undefined) return onClose()
    setError(refused)
  }
  const hear = (kind: string, on: boolean) => quiet && setQuiet({ ...quiet, kinds: on ? quiet.kinds.filter((entry) => entry !== kind) : [...quiet.kinds, kind] })
  return (
    <Dialog title={t('prj.notices.title')} description={t('prj.notices.hint')} open onClose={onClose}>
      {quiet === null ? (error ? <Callout tone="danger">{error}</Callout> : null) : (
        <Form error={error} onSubmit={() => void submit()}>
          {KINDS.map((kind) => <Checkbox key={kind} label={t(`prj.notices.${kind}`)} checked={!quiet.kinds.includes(kind)} onChange={(on) => hear(kind, on)} />)}
          <MultiSelectField label={t('prj.notices.projects')} values={quiet.projects.map(String)} options={frame.projects.slice(0, 500).map((project) => ({ value: String(project.id), label: project.name }))} onChange={(projects) => setQuiet({ ...quiet, projects: projects.map(Number) })} />
          <Buttons label={t('prj.save')} onClose={onClose} />
        </Form>
      )}
    </Dialog>
  )
}
