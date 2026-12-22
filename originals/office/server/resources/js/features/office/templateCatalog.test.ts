import { describe, expect, test } from 'vitest'
import { translatorFor } from '@/i18n'
import { templateGroups, templateImage, templateLabel } from './templateCatalog'

describe('template catalog', () => {
  test('each template has a unique ID and localized name and preview', () => {
    const ids = Object.values(templateGroups).flat()
    expect(new Set(ids).size).toBe(ids.length)
    for (const id of ids) {
      for (const locale of ['en', 'de'] as const) {
        expect(translatorFor(locale)(templateLabel(id))).not.toBe(templateLabel(id))
        expect(templateImage(id, locale)).toBe(`/templates/${id}-${locale}.png`)
      }
    }
  })
})
