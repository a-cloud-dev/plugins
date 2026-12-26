import { AppHeader, Button, Hotkey, RichText, Row, Spacer, Stack, Text, TextField, TitleField, useState, useT } from '@a-cloud/ui'
import { Newer } from '../page/Newer.tsx'
import { useAct } from '../shared/act.ts'
import { blocksOf, keysIn } from '../shared/blocks.ts'
import { useTemplate, type TemplateData } from '../shared/form.ts'
import { Frame } from '../shared/Frame.tsx'
import { usePages } from '../shared/pages.ts'
import { useMentions } from '../shared/people.ts'

const MOST_TITLE = 120

function Editor({ data, base, onAgain }: { data: TemplateData; base: string; onAgain: () => void }) {
  const t = useT()
  const act = useAct()
  const text = useTemplate(data, base, onAgain)
  const mentions = useMentions()
  const pages = usePages(0, data.frame.space?.id)
  const ready = text.title.trim() !== '' && !text.busy
  const heading = t(data.id === null ? 'template.new' : 'settings.templates.edit')
  return (
    <Frame title={heading} frame={data.frame} at="settings" act={act} readable>
      <AppHeader title={heading}>
        <Spacer />
        <Button onPress={text.drop}>{t('cancel')}</Button>
        <Button variant="filled" disabled={!ready} onPress={() => void text.save()}>
          {t('save')}
        </Button>
      </AppHeader>
      {ready ? <Hotkey keys="mod+enter" label={t('save')} onPress={() => void text.save()} /> : null}
      {text.newer ? <Newer onTake={() => void text.take()} onKeep={() => void text.save(true)} /> : null}
      {text.reason === '' ? null : <Text tone="danger">{text.reason}</Text>}
      <TitleField label={t('template.name')} placeholder={t('template.name')} value={text.title} autoFocus={data.id === null} onChange={(title) => text.change({ title: title.slice(0, MOST_TITLE) })} />
      <Stack columns={2} gap={3}>
        <TextField label={t('space.description')} maxLength={500} value={text.description} onChange={(description) => text.change({ description })} />
        <TextField label={t('emoji.pick')} maxLength={16} value={text.emoji} onChange={(emoji) => text.change({ emoji })} />
      </Stack>
      <Row>
        <Text tone="muted" size="small">
          {t('template.gaps')}
        </Text>
      </Row>
      <RichText
        label={t('edit.canvas')}
        placeholder={t('edit.placeholder')}
        value={text.doc}
        images={data.images}
        found={mentions.found}
        blocks={blocksOf(t, keysIn(text.doc), [])}
        pages={pages.found}
        onChange={(doc) => text.change({ doc: doc ?? { type: 'doc', content: [{ type: 'paragraph' }] } })}
        onSearch={mentions.onSearch}
        onPagesearch={pages.onSearch}
        onUpload={({ id }) => text.add(id)}
      />
    </Frame>
  )
}

export function EditTemplate(data: TemplateData) {
  const [round, setRound] = useState(0)
  const base = `/spaces/${data.frame.space?.key ?? ''}`
  return <Editor key={`${data.id}-${round}`} data={data} base={base} onAgain={() => setRound(round + 1)} />
}
