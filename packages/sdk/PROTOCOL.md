# Editor protocol

Editors run in an iframe. Subscribe with `subscribeHostMessages` before calling
`postReady`. React editors can use `PluginProvider` and `usePluginEditor`
instead. Register a save handler and call `setDirty` when the document changes.

The editor sends `acloud:ready` with `versions` and `capabilities`. The host
selects a common version and sends `acloud:init` with a `protocol` containing
the selected version and the intersection of capabilities. Version 1 supports
save, dirty, rpc, theme, navigate and export. An incompatible offer receives
`acloud:protocol-error` and the host does not initialize the editor. Older
editors without an offer and older hosts without a protocol field continue
using the legacy messages.

The host can send `acloud:request-save`. The editor replies with text or bytes
using the SDK save functions. The host replies with `acloud:saved` and a
revision, or `acloud:save-failed`. The React hook tracks edits made while a
save is pending. RPC requests carry an ID, action and payload, and receive
`acloud:rpc:result` with the same ID. Calls time out if the host does not
respond. Hosts must authorize each action independently.

For typed actions, augment the SDK module and use `typedRpcCall`:

```ts
declare module '@acloud/plugin-sdk' {
  interface EditorRpcActions {
    'example:lookup': { payload: { id: string }; result: { title: string } }
  }
}
```

Install dependencies and generate the shared UI with `npm install` first. The
shared UI preparation may require network access or an `ACLOUD_CORE` checkout
with the pinned revision. The TeX editor also requires its generated
`target/latex/embedded` assets.

Run `node tools/editor_preview.mjs tex` from the SDK repository and open the
printed /preview URL. Replace `tex` with the plugin directory name. Vite
provides hot reload. The preview uses a generated text file, keeps saves in
memory and rejects RPC calls. It does not connect to a production host.

## Drive project templates

Declare a template under its editor in plugin.toml. Include UTF-8 files in
`assets/templates/<editor-id>/<template-id>/` inside the package. Drive copies
the tree to the folder named below, inside a new project directory, and opens
the main file. A project requires files:read, files:write and the edit capability.

```toml
[[contributes.editors.templates]]
id = "journal"
label = "Journal"
folder = "TeX"
main = "main.tex"
```

Declare export formats as editor capabilities such as `export:pdf`. The host
can offer these actions when the editor supports their protocol messages.
