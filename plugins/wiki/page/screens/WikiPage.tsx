import { Avatar, Image, Row, Stack, StatusChip, Text, useRemember, useState, useT, type Doc } from '@a-cloud/ui'
import { Look } from '../dialogs/Look.tsx'
import { Relocate } from '../dialogs/Relocate.tsx'
import { Restrict } from '../dialogs/Restrict.tsx'
import { SaveTemplate } from '../dialogs/SaveTemplate.tsx'
import { Comments } from '../page/Comments.tsx'
import { Content } from '../page/Content.tsx'
import { Attachments, Backlinks, Labels } from '../page/Extras.tsx'
import { Bar, Gone, Header, type Tool } from '../page/Header.tsx'
import { useAct } from '../shared/act.ts'
import { fill, when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { reaches, type Attachment, type FrameData, type Node, type PageInfo, type Picture, type Reaction, type Remark } from '../shared/types.ts'

export type WikiPageData = {
  frame: FrameData
  page: PageInfo
  doc: Doc | null
  images: Picture[]
  children: Node[]
  labels: string[]
  known_labels: string[]
  reactions: Reaction[]
  backlinks: { id: number; title: string }[]
  attachments: Attachment[]
  comments: Remark[]
}

function Byline({ page }: { page: PageInfo }) {
  const t = useT()
  const edited = page.editor && page.edited_at ? fill(t('page.edited'), { name: page.editor.name, when: when(t, page.edited_at) }) : ''
  return (
    <Stack gap={2}>
      <Row gap={2}>
        <Avatar name={page.owner.name} label={fill(t('page.owner'), { name: page.owner.name })} showName />
      </Row>
      <Text tone="muted" size="small">
        {[edited, fill(t(page.readers === 1 ? 'page.views.one' : 'page.views.other'), { n: page.readers })].filter(Boolean).join(' · ')}
      </Text>
      <Row gap={2} wrap>
        {page.published ? null : <StatusChip label={t('page.unpublished')} signal="amber" />}
        {page.draft && page.published ? <StatusChip label={t('page.hasDraft')} signal="blue" to={`/pages/${page.id}/edit`} /> : null}
      </Row>
    </Stack>
  )
}

export function WikiPage(data: WikiPageData) {
  const { frame, page, doc, comments, attachments } = data
  const t = useT()
  const act = useAct()
  const [panel, setPanel] = useRemember(false, 'comments')
  const [wide, setWide] = useRemember(false, 'wide')
  const [tool, setTool] = useState<Tool>(null)
  const live = page.state === 'current' && !frame.space?.archived
  const canEdit = live && reaches(page.role, 'edit')
  const canComment = live && reaches(page.role, 'comment')
  const open = comments.filter((one) => one.parent === null && one.resolved_at === null).length
  const cover = attachments.find((one) => page.cover === `attachment:${one.id}`)
  const close = () => setTool(null)
  const writable = frame.spaces.filter((space) => reaches(space.role, 'edit'))
  return (
    <Frame title={page.title || t('untitled')} frame={frame} at="page" act={act}>
      <Header page={page} frame={frame} act={act} wide={wide} onWide={() => setWide(!wide)} onTool={setTool} />
      <Bar page={page} crumbs={frame.crumbs} comments={open} act={act} onComments={() => setPanel(!panel)} />
      <Gone page={page} act={act} />
      {cover ? <Image file={`picture-${cover.id}`} alt={t('look.cover')} /> : null}
      <Stack gap={6} aside={!wide}>
        <Stack gap={3}>
          <Content title={page.title || t('untitled')} doc={doc} images={data.images} pages={data.children} />
          <Labels page={page} labels={data.labels} known={data.known_labels} reactions={data.reactions} canEdit={canEdit} act={act} />
        </Stack>
        <Stack gap={4}>
          <Byline page={page} />
          <Attachments page={page} attachments={attachments} adding={tool === 'attach'} canEdit={canEdit} act={act} />
          <Backlinks pages={data.backlinks} />
        </Stack>
      </Stack>
      {panel ? <Comments page={page} doc={doc} comments={comments} canComment={canComment} act={act} onClose={() => setPanel(false)} /> : null}
      {frame.space && (tool === 'move' || tool === 'copy') ? <Relocate kind={tool} page={page.id} space={writable.find((one) => one.id === frame.space?.id) ?? writable[0] ?? frame.space} spaces={writable} act={act} onClose={close} /> : null}
      {tool === 'restrict' ? <Restrict page={page.id} act={act} onClose={close} /> : null}
      {tool === 'template' ? <SaveTemplate page={page.id} title={page.title} act={act} onClose={close} /> : null}
      {tool === 'look' ? <Look page={page} attachments={attachments} act={act} onClose={close} /> : null}
    </Frame>
  )
}
