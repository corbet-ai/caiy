---
name: house_personal_material_of_real_people
description: Personal material of real people (photos, video, voices, recordings, mail, contacts, documents) reaches a cloud store only encrypted on our side, with keys the provider never holds
ring: 0
class: house
---
# Personal material of real people

Photos, videos, voice recordings, mail, contacts, calendars and documents about real people go to a cloud store (any S3 service, any object or file provider) only after we encrypted them on our side, with keys the provider never holds.

- Encryption by the provider does not count: the provider holds that key.
- Accepted means: an encrypting copy tool (for example rclone crypt), a file system with client-side encryption, an application's own client-side encryption, age.
- Plain objects are only for data that is not personal: build caches, public material, packages.
- Only final, approved public exports leave plain.
- An exception needs the family maintainers' explicit word, asked for before the material moves.

**Why:** providers are not trusted with confidentiality; with machines that can read everything, encryption is the default, not an option.

**How to apply:** check this rule before any path that sends such material to a provider; a design that sends it in plain text is wrong, whatever it saves.
