import { definePlugin } from '@a-cloud/ui'
import { AddressBooks } from './screens/AddressBooks.tsx'
import { Bin } from './screens/Bin.tsx'
import { Often, Others } from './screens/Circles.tsx'
import { Directory, DirectoryCard } from './screens/Directory.tsx'
import { EditPerson } from './screens/EditPerson.tsx'
import { Exchange } from './screens/Exchange.tsx'
import { Exported } from './screens/Exported.tsx'
import { History } from './screens/History.tsx'
import { Importing } from './screens/Importing.tsx'
import { Merge } from './screens/Merge.tsx'
import { MergeChosen } from './screens/MergeChosen.tsx'
import { People } from './screens/People.tsx'
import { Person } from './screens/Person.tsx'
import { Print } from './screens/Print.tsx'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

definePlugin({
  views: { People, Directory, DirectoryCard, Often, Others, Person, Print, EditPerson, Merge, MergeChosen, Exchange, Importing, Exported, History, Bin, AddressBooks },
  messages: { en, de },
})
