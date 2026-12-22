import { Button, Dialog, Form, List, ListItem, Row, Select, Stack, TextField, useEffect, useForm, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { useAsk } from '../shared/act.ts'
import { named } from '../shared/format.ts'
import type { Space, TemplateRow } from '../shared/types.ts'

type Props = { spaces: Space[]; space: Space | undefined; parent: number | null; onClose: () => void }
type Data = { space: number; parent: number | null; title: string; template: string }

export function NewPage({ spaces, space, parent, onClose }: Props) {
  const t = useT()
  const ask = useAsk()
  const [templates, setTemplates] = useState<TemplateRow[]>([])
  const form = useForm<Data>({ space: space?.id ?? 0, parent, title: '', template: '' })
  const chosen = spaces.find((one) => one.id === form.data.space)
  const key = chosen?.key
  useEffect(() => {
    if (key !== undefined) void ask<TemplateRow[]>(`/spaces/${key}/templates`, []).then(setTemplates)
  }, [key])
  const pick = (id: string) => form.setData({ space: Number(id), parent: Number(id) === space?.id ? parent : null, template: '' })
  const rows = [{ id: '', title: t('template.blank'), description: t('template.blank.body'), emoji: '📄' }, ...templates]
  return (
    <Dialog title={t('page.new')} open onClose={onClose}>
      <Form error={form.error} onSubmit={() => form.post(post('/pages'))}>
        <Stack gap={3}>
          <TextField label={t('page.title')} placeholder={t('page.title.placeholder')} autoFocus {...form.field('title')} />
          {spaces.length > 1 ? (
            <Select label={t('nav.space')} search value={String(form.data.space)} onChange={pick} options={spaces.map((one) => ({ value: String(one.id), label: named(one.emoji, one.name) }))} />
          ) : null}
          <List label={t('template.choose')}>
            {rows.map((row) => (
              <ListItem
                key={row.id}
                title={row.title}
                description={row.description}
                leading={[{ kind: 'text', text: row.emoji || '📄' }]}
                selected={row.id === form.data.template}
                onPress={() => form.setData({ template: row.id })}
              />
            ))}
          </List>
          <Row align="end" gap={2}>
            <Button onPress={onClose}>{t('cancel')}</Button>
            <Button type="submit" variant="filled" disabled={form.processing}>
              {t('create')}
            </Button>
          </Row>
        </Stack>
      </Form>
    </Dialog>
  )
}
