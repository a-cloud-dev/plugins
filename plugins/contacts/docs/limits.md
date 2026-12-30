# Limits

- **A phone that moves a private contact under a new number.** Some programs move a contact by writing it into the other address book and deleting it in the old one. When the copy has the same UID, Contacts recognises it: it stays private, and is refused in the address book of somebody else. When the program gives the copy a new UID and leaves out the word "private" (`CLASS`), nothing says that it is the same contact. A name or a number alike is no proof, two people can share them. The copy is then an ordinary contact that everybody who reads the address book sees.
- **An address book without an owner takes no private contacts.** Its owner is gone and others still use it: nobody could see a private contact there. Phones get the answer 403 with this reason, an import names the line.
- **After the update to this version** phones that were not up to date with an address book that holds or held private contacts read it once more as a whole.
