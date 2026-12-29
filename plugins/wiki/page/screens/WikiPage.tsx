import { Avatar, Icon, Row, Stack, StatusChip, Text, TitleField, useEffect, useFormat, useRef, useRemember, useState, useT, useVisit, type Doc } from '@a-cloud/ui'
import { Excerpt } from '../dialogs/Excerpt.tsx'
import { Look } from '../dialogs/Look.tsx'
import { Owner } from '../dialogs/Owner.tsx'
import { Watchers } from '../dialogs/Watchers.tsx'
import { PageMore } from '../dialogs/PageMore.tsx'
import { Relocate } from '../dialogs/Relocate.tsx'
import { Restrict } from '../dialogs/Restrict.tsx'
import { Share } from '../dialogs/Share.tsx'
import { StatusPick } from '../dialogs/StatusPick.tsx'
import { SaveTemplate } from '../dialogs/SaveTemplate.tsx'
import { Asks } from '../page/Asks.tsx'
import { AboutSpace, Cover } from '../page/Banner.tsx'
import { Comments } from '../page/Comments.tsx'
import { Content } from '../page/Content.tsx'
import { Backlinks, Labels } from '../page/Extras.tsx'
import { Attachments } from '../page/Files.tsx'
import { Gone, Header, type Tool } from '../page/Header.tsx'
import { PostDay } from '../page/PostDay.tsx'
import { Unseen } from '../page/Unseen.tsx'
import { StatusLine } from '../page/StatusLine.tsx'
import type { Marks } from '../page/Reader.tsx'
import { useAct } from '../shared/act.ts'
import { minutes } from '../shared/doc.ts'
import { joined } from '../shared/format.ts'
import { leftOver } from '../shared/leftOver.ts'
import { marked, within } from '../shared/passage.ts'
import { Frame } from '../shared/Frame.tsx'
import { reaches, type AskRow, type Attachment, type Fill, type FrameData, type Node, type PageInfo, type Party, type Passage, type Picture, type Reaction, type Remark, type SpaceHome } from '../shared/types.ts'

export type WikiPageData = {
  frame: FrameData
  page: PageInfo
  doc: Doc | null
  images: Picture[]
  children: Node[]
  labels: string[]
  reactions: Reaction[]
  backlinks: { id: number; title: string }[]
  attachments: Attachment[]
  comments: Remark[]
  comments_cut: boolean
  commenting: boolean
  banner: boolean
  home: SpaceHome | null
  asks: AskRow[]
  blocks: Fill[]
}

function Byline({ page, doc, onStatus }: { page: PageInfo; doc: Doc | null; onStatus?: () => void }) {
  const t = useT()
  const { fill, when } = useFormat()
  const long = minutes(doc)
  const posted = page.posted_at === null ? '' : fill('blog.by', { name: page.owner.name, when: when(page.posted_at) })
  const changed = page.posted_at === null || page.version > 1
  const edited = changed && page.editor && page.edited_at ? fill('page.edited', { name: joined(t, [page.editor, ...page.with]), when: when(page.edited_at) }) : ''
  return (
    <Row gap={2} wrap>
      {page.owner.id === page.editor?.id ? <Avatar name={page.owner.name} /> : <Avatar name={page.owner.name} label={fill('page.owner', { name: page.owner.name })} showName />}
      <Text tone="muted" size="small">
        {[posted, edited, long < 2 ? '' : fill('page.minutes', { n: long })].filter(Boolean).join(' · ')}
      </Text>
      <StatusLine status={page.status} onChange={onStatus} />
      {page.restricted ? <Icon icon="lock" label={t('page.restricted')} signal="amber" /> : null}
      {page.news_since === null ? null : <StatusChip label={t('page.news')} signal="blue" to={`/pages/${page.id}/history?from=${page.news_since}&to=${page.version}`} />}
      {page.published ? null : <StatusChip label={t('page.unpublished')} signal="amber" />}
      {page.draft && page.published ? <StatusChip label={t('page.hasDraft')} signal="blue" to={`/pages/${page.id}/edit`} /> : null}
    </Row>
  )
}

function usePanel(page: number, shown: boolean): [boolean, (open: boolean) => void] {
  const visit = useVisit()
  const [panel, setPanel] = useState(shown)
  useEffect(() => setPanel(shown), [shown, page])
  const show = (open: boolean) => {
    setPanel(open)
    void visit('get', `/pages/${page}${open ? '?comments=true' : ''}`, undefined, { only: ['commenting'] })
  }
  return [panel, show]
}

function useThreads({ page, doc, comments }: WikiPageData, canComment: boolean, open: () => void) {
  const [thread, setThread] = useState<number | null>(null)
  const [about, setAbout] = useState<Passage | null>(null)
  useEffect(() => {
    setThread(null)
    setAbout(null)
  }, [page.id])
  const onOpen = (id: number) => {
    setThread(id)
    open()
  }
  const onComment = (passage: Passage) => {
    setAbout(within(doc, passage))
    open()
  }
  const marks: Marks = { shown: marked(comments, thread), onOpen, onComment: canComment ? onComment : undefined }
  return { marks, thread, about, setAbout }
}

export function WikiPage(data: WikiPageData) {
  const { frame, page, doc, comments, attachments } = data
  const t = useT()
  const act = useAct()
  const [panel, setPanel] = usePanel(page.id, data.commenting)
  const [wide, setWide] = useRemember(false, 'wide')
  const [tool, setTool] = useState<Tool>(null)
  const live = page.state === 'current' && !frame.space?.archived
  const canEdit = live && reaches(page.role, 'edit')
  const canComment = live && reaches(page.role, 'comment')
  const open = comments.filter((one) => one.parent === null && one.resolved_at === null).length
  const [chosen, setChosen] = useState<Party[]>([])
  const [shared, setShared] = useState(0)
  const close = () => {
    setTool(null)
    setChosen([])
    setShared((count) => count + 1)
  }
  const share = (people: Party[]) => {
    setChosen(people)
    setTool('share')
  }
  const [writing, setWriting] = useState(false)
  const toggle = (toWrite: boolean) => {
    setWriting(toWrite)
    setPanel(!panel)
  }
  const threads = useThreads(data, canComment, () => (panel ? undefined : setPanel(true)))
  const waiting = useRef<Promise<unknown>>(Promise.resolve())
  const tick = (item: number, done: boolean) => {
    waiting.current = waiting.current.then(() => act.run('put', `/pages/${page.id}/tick`, { version: page.version, item, done }))
  }
  const writable = frame.spaces.filter((space) => reaches(space.role, 'edit'))
  return (
    <Frame title={page.title || t('untitled')} frame={frame} at="page" act={act} titled readable={!wide && data.home === null}>
      <Header page={page} frame={frame} act={act} panel={panel} comments={open} onTool={setTool} onComments={() => toggle(false)} onWrite={() => toggle(true)} />
      <Gone page={page} act={act} />
      {live ? <Unseen page={page} doc={doc} comments={comments} asked={shared} onShare={share} /> : null}
      <Asks asks={data.asks} act={act} />
      <Cover page={page} attachments={attachments} drawn={data.banner} home={data.home !== null} canEdit={canEdit} act={act} />
      <TitleField label={t('page.title')} value={page.title || t('untitled')} mark={page.emoji || undefined} readOnly />
      {data.home && data.home.description !== '' ? <Text size="large">{data.home.description}</Text> : null}
      <Byline page={page} doc={doc} onStatus={canEdit && data.home === null ? () => setTool('status') : undefined} />
      {tool === 'day' && page.posted_at !== null ? <PostDay page={page.id} posted={page.posted_at} act={act} onClose={close} /> : null}
      <Stack gap={6} aside={data.home !== null}>
        <Content canEdit={canEdit} contents={data.home === null} title={page.title || t('untitled')} doc={doc} images={data.images} pages={data.children} fills={data.blocks} marks={threads.marks} onTick={canEdit && page.version > 0 ? tick : undefined} />
        {data.home ? <AboutSpace home={data.home} /> : null}
      </Stack>
      <Labels page={page} labels={data.labels} space={frame.space?.key ?? ''} reactions={data.reactions} canEdit={canEdit} act={act} />
      <Attachments page={page} attachments={leftOver(attachments, doc, page.cover)} adding={tool === 'attach'} canEdit={canEdit} act={act} />
      <Backlinks pages={data.backlinks} />
      {panel ? <Comments page={page} thread={threads.thread} about={threads.about} onAbout={threads.setAbout} comments={comments} cut={data.comments_cut} canComment={canComment} linked={data.commenting} writing={writing} act={act} onClose={() => setPanel(false)} /> : null}
      {frame.space && (tool === 'move' || tool === 'copy') ? <Relocate kind={tool} page={page.id} post={frame.post} space={writable.find((one) => one.id === frame.space?.id) ?? writable[0] ?? frame.space} spaces={writable} act={act} onClose={close} /> : null}
      {tool === 'more' ? <PageMore page={page} frame={frame} act={act} canEdit={canEdit} wide={wide} onWide={() => setWide(!wide)} onTool={setTool} onClose={close} /> : null}
      {tool === 'status' ? <StatusPick page={page} space={frame.space?.key ?? ''} act={act} onClose={close} /> : null}
      {tool === 'owner' ? <Owner page={page} act={act} onClose={close} /> : null}
      {tool === 'watchers' ? <Watchers page={page.id} act={act} onClose={close} /> : null}
      {tool === 'share' ? <Share page={page.id} me={page.me.id} chosen={chosen} act={act} onClose={close} /> : null}
      {tool === 'restrict' ? <Restrict page={page.id} owner={page.owner} me={page.me.id} act={act} onClose={close} /> : null}
      {tool === 'template' ? <SaveTemplate page={page.id} title={page.title} act={act} onClose={close} /> : null}
      {tool === 'excerpt' ? <Excerpt page={page.id} act={act} onClose={close} /> : null}
      {tool === 'look' ? <Look page={page} home={data.home !== null} attachments={attachments} act={act} onClose={close} /> : null}
    </Frame>
  )
}
