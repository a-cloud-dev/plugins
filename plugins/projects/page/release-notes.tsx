import { IconButton, Row, Section, Spacer, Stack, Text, TextField, ToggleChip, useRemember, useState } from '@a-cloud/ui'
import { useText } from './model.ts'
import type { IssueRow, Names } from './types.ts'

const LONGEST_COPY = 2000

export function notesOf(name: string, issues: IssueRow[], types: Names['types'], withKeys: boolean): string {
  const done = issues.filter((issue) => issue.resolved)
  const line = (issue: IssueRow) => `- ${issue.summary}${withKeys ? ` (${issue.key})` : ''}`
  const parts = types.flatMap((type) => {
    const own = done.filter((issue) => issue.typeId === type.id)
    return own.length === 0 || type.level > 1 ? [] : [`## ${type.name}\n\n${own.map(line).join('\n')}`]
  })
  return parts.length === 0 ? '' : [`# ${name}`, ...parts].join('\n\n')
}

export function ReleaseNotes({ name, issues, names }: { name: string; issues: IssueRow[]; names: Names }) {
  const t = useText()
  const [keys, setKeys] = useRemember(false, 'release.keys')
  const [own, setOwn] = useState<string | null>(null)
  const written = own ?? notesOf(name, issues, names.types, keys)
  const isCopied = written !== '' && written.length <= LONGEST_COPY
  const toggle = (next: boolean) => {
    setKeys(next)
    setOwn(null)
  }
  return (
    <Section title={t('prj.publish.notes')} hint={t('prj.publish.notesHint')}>
      {written === '' && own === null ? <Text tone="muted">{t('prj.publish.none')}</Text> : (
        <Stack gap={2}>
          <Row gap={2}>
            <ToggleChip label={t('prj.publish.keys')} pressed={keys} onChange={toggle} />
            <Spacer />
            {isCopied ? <IconButton icon="copy" label={t('prj.publish.copy')} copy={written} /> : null}
          </Row>
          <TextField label={t('prj.publish.notes')} multiline value={written} onChange={setOwn} />
        </Stack>
      )}
    </Section>
  )
}
