import { Row, Select } from '@a-cloud/ui'
import { isChoice } from './field-editor.tsx'
import { PRIORITIES, useText } from './model.ts'
import type { Config, Question } from './types.ts'

type Text = (key: string) => string
type Choice = { value: string; label: string }

export function choicesFor(field: string, config: Config, t: Text): Choice[] {
  if (field === 'priority') return PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key) }))
  if (field === 'component') return config.components.map(({ id, name }) => ({ value: String(id), label: name }))
  const own = config.fields.find(({ id }) => field === `own:${id}`)
  return own && isChoice(own.kind) ? own.options.map((option) => ({ value: option, label: option })) : []
}

export function ordered(questions: Question[]): Question[] {
  return questions.map((question, at) => {
    const { when, ...plain } = question
    return when && questions.slice(0, at).some(({ field }) => field === when.field) ? question : plain
  })
}

type WhenProps = { question: Question; before: Question[]; config: Config; nameOf: (field: string) => string; onChange: (when: Question['when']) => void }

export function WhenPart({ question, before, config, nameOf, onChange }: WhenProps) {
  const t = useText()
  const sources = before.filter(({ field }) => choicesFor(field, config, t).length > 0)
  if (question.field === 'summary' || sources.length === 0) return null
  const { when } = question
  const name = nameOf(question.field)
  const pick = (field: string) => onChange(field === '' ? undefined : { field, value: choicesFor(field, config, t)[0]!.value })
  return (
    <Row gap={2} wrap>
      <Select compact label={`${t('prj.form.when')}: ${name}`} value={when?.field ?? ''} options={[{ value: '', label: t('prj.form.always') }, ...sources.map(({ field, title }) => ({ value: field, label: `${t('prj.form.when')} ${title || nameOf(field)}` }))]} onChange={pick} />
      {when ? <Select compact label={`${t('prj.form.is')}: ${name}`} value={when.value} options={choicesFor(when.field, config, t)} onChange={(value) => onChange({ ...when, value })} /> : null}
    </Row>
  )
}
