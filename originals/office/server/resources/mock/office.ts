import type { PageResult } from './pages.ts'

type Json = Record<string, unknown>
type Mode = 'ok' | 'conflict' | 'fail' | 'locked'

export type OfficeMock = { revision: number; model: Json; saves: Json[]; mode: Mode; copies: string[] }

const FILE_ID = 9001
const PERSON = { id: 1, username: 'admin', displayName: 'Admin' }

function paragraph(id: string, text: string, extra: Json = {}): Json {
  return { type: 'paragraph', attrs: { id, ...extra }, content: [{ type: 'text', text }] }
}

function seedModel(): Json {
  return {
    kind: 'document',
    doc: {
      type: 'doc',
      content: [
        { type: 'heading', attrs: { id: 'b1', level: 1 }, content: [{ type: 'text', text: 'Lebenslauf' }] },
        paragraph('b2', 'Dies ist ein Beispieldokument für die Tests.'),
        { type: 'paragraph', attrs: { id: 'b3', list: { numId: 4, level: 0, kind: 'ordered', format: 'decimal', text: '%1.' } }, content: [{ type: 'text', text: 'Erster Punkt' }] },
        { type: 'paragraph', attrs: { id: 'b4', list: { numId: 4, level: 0, kind: 'ordered', format: 'decimal', text: '%1.' } }, content: [{ type: 'text', text: 'Zweiter Punkt' }] },
        { type: 'opaqueBlock', attrs: { id: 'b5', label: 'Diagramm', ref: 'x1', text: 'Diagramm (wird unverändert behalten)' } },
        paragraph('b6', 'Letzter Absatz.'),
      ],
    },
    styles: [],
    defaults: { fontFamily: 'Arial', fontSize: 11, paragraph: { spacing: { before: 0, after: 8, line: 1.15, lineRule: 'auto' } } },
    page: { width: 595.3, height: 841.9, margin: { top: 72, right: 72, bottom: 72, left: 72 }, landscape: false },
    headers: [],
    comments: [],
    media: [],
  }
}

export function createOfficeMock(): OfficeMock {
  return { revision: 1, model: seedModel(), saves: [], mode: 'ok', copies: [] }
}

function entry(mock: OfficeMock): Json {
  return { id: FILE_ID, name: 'Lebenslauf.docx', isDir: false, size: 1000, mime: 'application/vnd.openxmlformats-officedocument.wordprocessingml.document', etag: `r${mock.revision}`, modifiedAt: 1_700_000_000, createdAt: 1_700_000_000, trashedAt: null, owner: PERSON, modifiedBy: PERSON, canEdit: true, canDelete: true, canShare: true, isMount: false, isStarred: false, isShared: false, hasThumbnail: false, place: null }
}

export function officePage(mock: OfficeMock, path: string): PageResult | null {
  if (path !== `/office/${FILE_ID}`) return null
  return {
    component: 'office/Editor',
    props: {
      editor: {
        file: entry(mock),
        kind: 'document',
        permission: 'edit',
        revision: `r${mock.revision}`,
        blank: false,
        readOnly: null,
        kept: [],
        limits: { maxModelBytes: 50_000_000, maxCells: 1_000_000, maxParagraphs: 100_000, maxSlides: 500, maxImageBytes: 10_000_000, checkpointSeconds: 600 },
        summary: { modelBytes: 2000, cells: 0, paragraphs: 6, slides: 0 },
        parentId: 1,
      },
    },
  }
}

export type OfficeReply = { status: number; body: unknown }

export function officeApi(mock: OfficeMock, method: string, path: string, body: Json): OfficeReply | null {
  if (path === '/__mock/office') {
    if (method === 'POST' && typeof body.mode === 'string') mock.mode = body.mode === 'conflict' || body.mode === 'fail' || body.mode === 'locked' ? body.mode : 'ok'
    return { status: 200, body: { mode: mock.mode, revision: mock.revision, saves: mock.saves.length, copies: mock.copies, model: mock.model } }
  }
  if (path === `/office/${FILE_ID}/model` && method === 'GET') return { status: 200, body: mock.model }
  if (path === `/office/${FILE_ID}/copy` && method === 'POST') {
    const name = typeof body.name === 'string' ? body.name : 'Kopie'
    mock.copies.push(name)
    return { status: 200, body: { ...entry(mock), id: FILE_ID + mock.copies.length, name: `${name}.docx` } }
  }
  if (path === `/office/${FILE_ID}` && method === 'PUT') {
    if (mock.mode === 'fail') return { status: 500, body: { code: 'server_error', message: 'Fehler' } }
    if (mock.mode === 'locked') return { status: 423, body: { code: 'locked', message: 'Gesperrt' } }
    if (mock.mode === 'conflict' || body.revision !== `r${mock.revision}`) return { status: 409, body: { code: 'revision_conflict', message: 'Die Datei wurde geändert.' } }
    mock.revision += 1
    mock.model = typeof body.model === 'object' && body.model !== null ? { ...body.model } : mock.model
    mock.saves.push({ isCheckpoint: body.isCheckpoint, revision: body.revision })
    return { status: 200, body: { file: entry(mock), revision: `r${mock.revision}`, kept: [] } }
  }
  return null
}
