import { Button, Row, Section, useT } from '@a-cloud/ui'
import type { Act } from './act.ts'

export function Archive({ title, path, act }: { title: string; path: string; act: Act }) {
  const t = useT()
  const start = (form: string) => void act.run('post', path, { form })
  return (
    <Section title={title} hint={t('export.archive.hint')}>
      <Row gap={2} wrap>
        <Button disabled={act.busy} onPress={() => start('html')}>
          {t('export.html.zip')}
        </Button>
        <Button disabled={act.busy} onPress={() => start('markdown')}>
          {t('export.markdown.zip')}
        </Button>
      </Row>
    </Section>
  )
}
