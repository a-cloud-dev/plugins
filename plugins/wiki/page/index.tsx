import { definePlugin } from '@a-cloud/ui'
import { Blog } from './screens/Blog.tsx'
import { ClosedPage } from './screens/ClosedPage.tsx'
import { EditPage } from './screens/EditPage.tsx'
import { EditTemplate } from './screens/EditTemplate.tsx'
import { ExportFiles } from './screens/ExportFiles.tsx'
import { ExportSpace } from './screens/ExportSpace.tsx'
import { History } from './screens/History.tsx'
import { Home } from './screens/Home.tsx'
import { Mine } from './screens/Mine.tsx'
import { Search } from './screens/Search.tsx'
import { Settings } from './screens/Settings.tsx'
import { SpacePages } from './screens/SpacePages.tsx'
import { SeveralPages } from './screens/SeveralPages.tsx'
import { SpaceFiles } from './screens/SpaceFiles.tsx'
import { Spaces } from './screens/Spaces.tsx'
import { Tasks } from './screens/Tasks.tsx'
import { Transfer } from './screens/Transfer.tsx'
import { Trash } from './screens/Trash.tsx'
import { WikiPage } from './screens/WikiPage.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({
  views: { Home, Spaces, SpacePages, SeveralPages, SpaceFiles, Blog, WikiPageView: WikiPage, EditPage, EditTemplate, ClosedPage, History, Mine, Search, Tasks, Trash, Settings, ExportFiles, ExportSpace, TransferView: Transfer },
  messages: { en, de },
})
