import * as glue from './acloud_editor_wasm.js'
import { createHandler } from './worker-handler.js'

const handle = createHandler(glue)

self.onmessage = async (event) => {
  const { response, transfer } = await handle(event.data)
  self.postMessage(response, transfer)
}
