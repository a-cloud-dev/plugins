type Call = (...args: unknown[]) => unknown

const SPACE = 'placeholder.deferred'
const AGAIN_MS = 3000

export class Rest {
  private slots = 0
  private first: WebAssembly.Exports = {}
  private table: WebAssembly.Table | undefined
  private isHere = false

  constructor(private address: string) {}

  begin(module: WebAssembly.Module, imports: WebAssembly.Imports): WebAssembly.Instance {
    const standIns = new Proxy({}, { get: (_, slot) => this.standIn(Number(slot)) })
    const instance = new WebAssembly.Instance(module, { ...imports, [SPACE]: standIns })
    this.first = instance.exports
    this.table = Object.values(this.first).find((one): one is WebAssembly.Table => one instanceof WebAssembly.Table && one.length === this.slots)
    return instance
  }

  async load(): Promise<void> {
    while (!this.isHere) {
      const module = await WebAssembly.compileStreaming(fetch(this.address, { priority: 'low' })).catch(() => null)
      if (module) this.join(module)
      else await new Promise((again) => setTimeout(again, AGAIN_MS))
    }
  }

  private standIn(slot: number): Call {
    this.slots += 1
    return (...args) => {
      if (!this.isHere) this.join(new WebAssembly.Module(this.awaited()))
      return (this.table?.get(slot) as Call)(...args)
    }
  }

  private awaited(): ArrayBuffer {
    const request = new XMLHttpRequest()
    request.open('GET', this.address, false)
    request.responseType = 'arraybuffer'
    request.send()
    if (request.status !== 200) throw new WebAssembly.RuntimeError('the rest of the engine did not load')
    return request.response as ArrayBuffer
  }

  private join(module: WebAssembly.Module): void {
    if (this.isHere) return
    new WebAssembly.Instance(module, { primary: this.first })
    this.isHere = true
  }
}
