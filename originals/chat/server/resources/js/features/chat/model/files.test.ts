import { describe, expect, test } from 'vitest'
import { messageOf } from '../fixtures'
import { chatTranslator } from '../messages'
import { canSaveToFiles, fileHref, fileRoleOf } from './files'

describe('files in chat', () => {
  test('only the two sharing roles exist and anything else is a viewer', () => {
    expect(fileRoleOf('editor')).toBe('editor')
    expect(fileRoleOf('owner')).toBe('viewer')
  })

  test('a file chip links to the file in Files', () => {
    expect(fileHref(42)).toBe('/files/42')
  })

  test('images and attachments can be saved, plain text and deleted messages cannot', () => {
    const media = { id: 'm1', name: 'a.png', mime: 'image/png', size: 1, image: true }
    expect(canSaveToFiles(messageOf({ media }))).toBe(true)
    expect(canSaveToFiles(messageOf())).toBe(false)
    expect(canSaveToFiles(messageOf({ media, redacted: true }))).toBe(false)
  })

  test('each sharing role has a one-line explanation in English and German', () => {
    const en = chatTranslator('en')
    const de = chatTranslator('de')
    expect(en('chat.files.help.viewer')).toBe('Everyone in this room can open it.')
    expect(en('chat.files.help.editor')).toBe('Everyone in this room can edit it.')
    expect(de('chat.files.help.editor')).toContain('bearbeiten')
  })
})
