import { Button, Dialog, Form, Row, Select, Stack, Text, TextField, useForm, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { ACCESS, readRole } from '../shared/roles.ts'
import type { Role } from '../shared/types.ts'
import { inWords } from '../shared/visits.ts'

const STARTERS = ['team', 'knowledge', 'project', 'blank']
const PERSONAL = 'personal'
type Data = { name: string; key: string; description: string; emoji: string; starter: string; default_role: Role | null }

export const keyFrom = (name: string): string => {
  const words = name.normalize('NFD').toUpperCase().replace(/[^A-Z0-9 ]/g, '').split(' ').filter(Boolean)
  return words.length > 1 ? words.map((word) => word.slice(0, 1)).join('').slice(0, 10) : (words[0] ?? '').slice(0, 10)
}

export function NewSpace({ personal, onClose }: { personal: boolean; onClose: () => void }) {
  const t = useT()
  const [ownKey, setOwnKey] = useState(false)
  const form = useForm<Data>({ name: '', key: '', description: '', emoji: '', starter: 'team', default_role: null })
  const own = form.data.starter === PERSONAL
  const starters = personal ? STARTERS : [...STARTERS, PERSONAL]
  const rename = (name: string) => form.setData(ownKey ? { name } : { name, key: keyFrom(name) })
  return (
    <Dialog title={t('space.new')} open onClose={onClose}>
      <Form error={form.error ?? inWords(form.errors, t).visit} onSubmit={() => form.post(post(own ? '/personal' : '/spaces'))}>
        <Stack gap={3}>
          <Select label={t('space.starter')} value={form.data.starter} onChange={(starter) => form.setData({ starter })} options={starters.map((value) => ({ value, label: t(`starter.${value}`) }))} />
          {own ? (
            <Text tone="muted">{t('starter.personal.help')}</Text>
          ) : (
            <>
              <TextField label={t('space.name')} autoFocus required maxLength={120} {...form.field('name')} onChange={rename} />
              <TextField
                label={t('space.key')}
                hint={t('space.key.help')}
                required
                maxLength={32}
                {...form.field('key')}
                onChange={(key) => {
                  setOwnKey(true)
                  form.setData({ key: key.toUpperCase() })
                }}
              />
              <TextField label={t('space.description')} multiline maxLength={2000} {...form.field('description')} />
              <Select label={t('settings.default')} value={form.data.default_role ?? ''} onChange={(value) => form.setData({ default_role: readRole(value) })} options={ACCESS.map((value) => ({ value, label: t(`access.${value || 'none'}`) }))} />
            </>
          )}
          <Row align="end" gap={2}>
            <Button onPress={onClose}>{t('cancel')}</Button>
            <Button type="submit" variant="filled" disabled={form.processing || (!own && form.data.name.trim() === '')}>
              {t('create')}
            </Button>
          </Row>
        </Stack>
      </Form>
    </Dialog>
  )
}
