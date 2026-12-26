import { Button, IconButton, Row, Select, Stack, Text, TextField } from '@a-cloud/ui'
import { useText } from './model.ts'
import type { OwnField, Shape } from './types.ts'

const MOST = 5
const PLAIN = ['summary', 'description']
const KINDS = ['text', 'paragraph', 'url']

export function shapeField(id: string, fields: OwnField[], t: (key: string) => string): string {
  if (PLAIN.includes(id)) return t(`prj.field.${id}`)
  return fields.find((field) => `field:${field.id}` === id)?.name ?? ''
}

export function Shapes({ shapes, fields, onChange }: { shapes: Shape[]; fields: OwnField[]; onChange: (shapes: Shape[]) => void }) {
  const t = useText()
  const offered = [...PLAIN, ...fields.filter(({ kind }) => KINDS.includes(kind)).map(({ id }) => `field:${id}`)]
  const options = offered.map((value) => ({ value, label: shapeField(value, fields, t) }))
  const put = (at: number, changes: Partial<Shape>) => onChange(shapes.map((shape, index) => (index === at ? { ...shape, ...changes } : shape)))
  return (
    <Stack gap={2}>
      {shapes.map((shape, at) => (
        <Row key={at} gap={2} wrap>
          <Select label={t('prj.step.patternField')} value={shape.field} options={options} onChange={(field) => put(at, { field })} />
          <TextField label={t('prj.step.pattern')} maxLength={500} value={shape.pattern} onChange={(pattern) => put(at, { pattern })} />
          <IconButton icon="trash" label={`${t('prj.delete')}: ${shapeField(shape.field, fields, t)}`} onPress={() => onChange(shapes.filter((_, index) => index !== at))} />
        </Row>
      ))}
      {shapes.length === 0 ? null : <Text tone="muted" size="small">{t('prj.step.patternHint')}</Text>}
      <Row><Button variant="text" disabled={shapes.length >= MOST} onPress={() => onChange([...shapes, { field: 'summary', pattern: '' }])}>{t('prj.step.patternAdd')}</Button></Row>
    </Stack>
  )
}
