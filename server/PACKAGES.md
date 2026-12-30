# Packages

Every package the server uses, what it's for, and why that isn't written here. `check.sh` compares this list with `Cargo.toml`, and looks
for known security problems in these and in what they bring along. `Cargo.lock` fixes every version. A new package needs a reason here
first.

| Package | Used by | For | Why it isn't written here |
|---|---|---|---|
| `aws-lc-rs` | printshop | passkey signatures, SHA-256, random numbers, and TLS for `rustls` | cryptography is never ours |
| `base64` | printshop | passkeys and sign-in tokens | the others bring it anyway |
| `fancy-regex` | rules | the patterns that read orders and names | some look ahead or behind, which the usual `regex` can't |
| `httparse` | printshop | the first lines of a request | it reads what strangers send |
| `jiff` | both | dates, time zones and daylight saving | easy to get wrong |
| `mail-parser` | printshop | orders sent as email | many encodings, and parts within parts |
| `md5` | both | names of pictures and copies that exist already | small, and brings nothing along. Not used for security |
| `quick-xml` | both | what's inside 3MF files, and characters such as `&eacute;` | it reads files we don't trust |
| `rustls` | printshop | TLS to printers, Bambu and GitHub | cryptography is never ours |
| `serde` | both | giving JSON types that are checked when it's built | the usual way, and a lot of code |
| `serde_json` | both | reading and writing JSON, in its exact mode: the usual one reads some numbers a little wrong | the same |
| `unicode-normalization` | rules | names with accents, which a Mac writes differently | large tables |
| `ureq` | printshop | asking Bambu, MakerWorld and GitHub | redirects, compression and timeouts, with servers that aren't ours |
| `zip` | printshop | opening 3MF files | compression, in files we don't trust |

Written here: MQTT, the web server around `httparse`, routes and access, saving files, and all the rules.
