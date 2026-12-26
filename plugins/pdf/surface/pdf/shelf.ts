import type { SurfaceArea } from '@a-cloud/ui/surface'
import type { OpenFile } from '../core/file.ts'
import type { Session } from './session.ts'

const MOST_MS = 20_000

export class Shelf {
  private waiting: ((version: string) => void)[] = []

  constructor(
    private surface: Pick<SurfaceArea<OpenFile>, 'send' | 'onMessage' | 'read'>,
    private session: Pick<Session, 'merge'>,
    public version: string,
  ) {
    surface.onMessage(({ type, data }) => {
      if (type === 'fresh') this.waiting.splice(0).forEach((answer) => answer(String(data)))
    })
  }

  async newer(): Promise<boolean> {
    try {
      const version = await this.fresh()
      if (version === this.version) return false
      if (!(await this.session.merge(new Uint8Array(await this.surface.read('content'))))) return false
      this.version = version
      return true
    } catch {
      return false
    }
  }

  private fresh(): Promise<string> {
    return new Promise((resolve, reject) => {
      this.waiting.push(resolve)
      if (this.waiting.length === 1) this.surface.send('fresh')
      setTimeout(() => reject(new Error('the page did not answer')), MOST_MS)
    })
  }
}
