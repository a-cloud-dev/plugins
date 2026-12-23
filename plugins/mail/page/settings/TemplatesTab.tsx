import { Button, List, ListItem, Section, useState, useT } from '@a-cloud/ui'
import { TemplateDialog } from '../parts/TemplateDialog.tsx'
import { post, put, remove } from '../generated.ts'
import { Confirm } from '../shared/Confirm.tsx'
import type { TemplateRow } from '../shared/types.ts'
import { plain } from '../state/writing.ts'
import type { TabProps } from './tab.ts'

export function TemplatesTab({ view, teller, here }: TabProps) {
  const t = useT()
  const [asked, setAsked] = useState<{ template?: TemplateRow; removing?: boolean } | null>(null)
  const template = asked?.template
  return (
    <Section title={t('tab.templates')} hint={t('template.why')}>
      <List empty={t('template.none')}>
        {view.templates.map((row) => (
          <ListItem key={row.id} title={row.name} description={[row.subject, plain(row.body).replaceAll('\n', ' ')].filter(Boolean).join(' – ')} leading={[{ kind: 'icon', icon: 'copy', label: t('template') }]} actions={[{ id: 'edit', icon: 'edit', label: t('edit') }, { id: 'remove', icon: 'trash', label: t('remove') }]} onAction={(id) => setAsked({ template: row, removing: id === 'remove' })} />
        ))}
      </List>
      <Button variant="outlined" onPress={() => setAsked({})}>{t('template.new')}</Button>
      {asked && !asked.removing ? (
        <TemplateDialog
          start={template ?? { name: '', subject: '', body: null }}
          teller={teller}
          onClose={() => setAsked(null)}
          onSave={async (input) => ((template ? await teller.run('put', put(`/templates/${template.id}`), input, here) : await teller.run('post', post('/templates'), input, here)) ? true : null)}
        />
      ) : null}
      {template && asked?.removing ? <Confirm title={t('template.remove')} why={template.name} onClose={() => setAsked(null)} onYes={() => void teller.run('delete', remove(`/templates/${template.id}`), {}, here)} /> : null}
    </Section>
  )
}
