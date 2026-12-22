import { Button, List, ListItem, Row, Section, Stack, useState } from '@a-cloud/ui'
import { NewBoard } from './board-new.tsx'
import { get } from './generated.ts'
import { useText } from './model.ts'
import type { SettingsProps } from './settings.tsx'

export function Boards({ project, boards }: SettingsProps) {
  const t = useText()
  const [adding, setAdding] = useState(false)
  return (
    <Section title={t('prj.settings.boards')} hint={t('prj.settings.boardsHint')}>
      <Stack gap={3}>
        <List label={t('prj.settings.boards')}>
          {boards.map((board) => (
            <ListItem key={board.id} title={board.name} meta={t(`prj.board.kind.${board.kind}`)} to={get(`/${project.key}/boards/${board.id}`)} />
          ))}
        </List>
        <Row gap={2}><Button variant="outlined" onPress={() => setAdding(true)}>{t('prj.board.create')}</Button></Row>
        {adding ? <NewBoard project={project} onClose={() => setAdding(false)} /> : null}
      </Stack>
    </Section>
  )
}
