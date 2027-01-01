# Research: The Server in Rust

**Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

Measured on the owner's Mac mini (Apple silicon, OrbStack), with Rust 1.101 in the official `rust:slim` container. Rust isn't
installed on the Mac itself, and doesn't need to be. "Tested" means it was run for this plan; the rest is a judgment.

## Today's server, for comparison

| What | Measured |
|---|---|
| Code | about 9,200 lines in 38 modules, none with declared types, and 5,800 lines of tests with 497 cases |
| Memory | 31 MB |
| `/api/state`, `/api/projects`, `/api/catalog` | 3 ms, 9 ms and 1 ms, on the computer itself |
| Container | 413 MB unpacked, 102 MB to download |
| Taking a lock | over 100 places, with 14 locks |

So speed and memory aren't reasons for the rewrite. SC-007 only asks that they don't get worse.

### Both servers, measured once everything was built

`compare/measure.py 3` on 2026-12-30: both in one container, with the household of `printshop-rust.local`, its two printers
reporting every second, and a request to each in turn. The middle value of three minutes, and what 19 of 20 stayed within.

| What | Today's server | The new one |
|---|---|---|
| Ready after starting | 135 ms | 25 ms |
| The page itself | 2.5 ms, 2.8 ms | 0.9 ms, 1.1 ms |
| `/api/state` | 7.4 ms, 8.2 ms | 1.9 ms, 2.2 ms |
| `/api/projects` | 8.5 ms, 9.4 ms | 2.3 ms, 2.6 ms |
| `/api/catalog` | 1.0 ms, 1.2 ms | 0.3 ms, 0.4 ms |
| `/api/usage` | 1.4 ms, 1.9 ms | 0.4 ms, 0.7 ms |
| Memory at the end, and at most | 39.5 MB, 42.6 MB | 14.8 MB, 16.6 MB |
| Of that, its own rather than files it reads | 25.5 MB | 8.3 MB |
| Work, of one processor | 3.8 % | 1.0 % |

SC-007 holds. The new server's memory didn't grow during the three minutes.

That was with one request at a time. In the trial it had more than today's server after two days: Linux's allocator gives
threads that run at the same time a pool each, and keeps them. So the container sets `MALLOC_ARENA_MAX=2`. With made-up data
and up to 32 requests at once, its own memory ended at 8 MB instead of 27 MB, and it answered as fast. It still has to be
measured with the owner's data after the trial.

## 1. Printers' certificates

**Decision**: `rustls`, with the saved fingerprint checked during the handshake. Where it can't read a certificate because it's
version 1, our own code takes the public key out of it and checks the signature with that.

**Tested** against made-up certificates, over TLS 1.2 unless noted:

| Certificate or connection | `rustls` |
|---|---|
| Version 3, 2048 bits, also over TLS 1.3 | connects |
| Expired; signed with SHA-1; P-256 | connects |
| **Version 1** | **refused**: `UnsupportedCertVersion` |
| 1024 bits | refused |
| Only old ciphers (CBC, or RSA key exchange) | refused |

Today's server accepts a version 1 certificate, so without the extra step a printer that has one would stop working. The last two
rows are what current OpenSSL refuses by default as well, so they're no loss, but that has to be confirmed by the comparison.

**A real one**: a P2S has a version 3 certificate, with an RSA key of 4096 bits, signed with RSA and SHA-256. It connects over TLS
1.3. This was read in one handshake on 2026-12-30, without logging in, as the owner had approved. What other models have isn't known,
so version 1 stays covered. The connection problem has to say which of these it was in the log, so a tester can
report it.

**Rejected**: OpenSSL through a package. It accepts everything today's server does, but is a large C library with its own updates.

## 2. Cryptography

**Decision**: `aws-lc-rs`, for TLS, passkey signatures (P-256, Ed25519, RSA), SHA-256 and random numbers.

**Why**: `rustls` marks its other choice, `ring`, as deprecated, since it lacks post-quantum algorithms. The interface is nearly
the same. It builds in the official container without anything extra.

## 3. The web server

**Decision**: a small one of our own: a thread for each connection, and `httparse` to read requests. About what Python's
`http.server` gives today.

| Choice | Packages it brings |
|---|---|
| `httparse` | 1 |
| `tiny_http` | 5 |
| `hyper` with `tokio` | 15 |
| `axum` with `tokio` | 46 |

**Why**: Caddy is always in front, there's one household, and the principle is to stay small. Threads also suit following
printers, which is mostly waiting.

**What it takes**: reading requests from strangers by hand is where mistakes hurt. So: one way to read a length, `Content-Length`,
given once; `Transfer-Encoding` is refused, as is a second `Host`; limits on the size of headers, their number, the body and the
time each takes; a limit on connections; and a connection closes after any error. Tests send broken requests on purpose.

**Rejected**: `axum`, the usual modern choice. It's better for many visitors at once. Server push, which comes later, needs only a
connection that stays open, and a thread can do that.

## 4. The other packages

**Decision**: the 14 below. With what they bring, 66 are built into the server. **Tested**: all of them build together in 18
seconds, which is most of what a build costs.

| Package | For | Why not ours |
|---|---|---|
| `serde`, `serde_json` | JSON files, requests and reports | checks every field when it's built |
| `rustls`, `aws-lc-rs` | TLS, passkeys, fingerprints | cryptography is never ours |
| `ureq` | asking Bambu, MakerWorld and GitHub | redirects, compression and timeouts, from servers we don't control |
| `httparse` | reading requests | parsing what strangers send |
| `jiff` | dates, time zones and daylight saving | easy to get wrong |
| `fancy-regex` | the patterns that read orders and names | 24 lines of them look ahead or behind, which `regex` can't |
| `zip` | opening 3MF files | compression, from files we don't trust |
| `quick-xml` | what's inside them, and characters like `&eacute;` | the same |
| `mail-parser` | orders sent as email | encodings and nested parts |
| `unicode-normalization` | names typed on a Mac and elsewhere | large tables |
| `md5` | names of pictures and saved copies, which exist already | small, and has no packages of its own |
| `base64` | passkeys | brought by others anyway |

- **Ours**: MQTT, routes and access, saving files, reading web pages as text, the updates protocol, and all rules.
- **Trusted authorities** for Bambu and GitHub come from Debian's `ca-certificates`, so there's no package for them.
- **Kept safe**: `Cargo.lock` fixes every version with a checksum. `cargo audit` runs before each release and in GitHub's checks.
- `jiff` is used in its 1.x version, and `base64` in the version that others bring, so there's one copy of it.

## 5. Rules apart from the rest

**Decision**: two packages of our own. `rules` holds what printshop decides, and can't reach files, the network or the clock.
`printshop` is the program around it. `rules` is also built for the browser as a check, though nothing uses that yet.

**Tested**: every package `rules` needs builds for the browser (`wasm32-unknown-unknown`) in 3 seconds.

**Why**: a separate package makes the separation something the compiler enforces, with a list of forbidden functions for what the
standard library offers. That's what the demo needs later.

## 6. Shared data

**Decision**: one `Shop` holds everything that's shared, behind one lock. A change is an event given to it, with the time. It
answers with what to do next: files to save, printers to connect again.

- Files are saved before the lock is let go, as today, so the file and memory can't disagree. That takes milliseconds.
- Anything slow happens outside it: reading folders, asking Bambu, reading screenshots, sending files.
- In Rust the data can't be reached without the lock, so forgetting it doesn't compile. One lock also can't deadlock.

**Rejected**: a lock for each part, as today, which makes the order they're taken in matter. A thread that owns the data and gets
messages does the same as this with more code.

## 7. Data files

**Decision**: the same files, with every known field given a type and every unknown one kept.

- **Layout**: today's files have an indent of one space and unescaped letters. `serde_json` can write the same, in the same order,
  so a file changes only where its contents did.
- **Numbers** keep the way they were written, so 18 stays 18 and 18.0 stays 18.0. `serde_json` needs its `float_roundtrip`
  feature for that: without it, some numbers are read a little wrong, which recordings of today's server showed.
- **A field of the wrong kind**, such as a weight typed as text by hand, mustn't stop a server that starts today. It's read as
  today's server would, or as if missing, and logged. Before the first save the file is copied beside the daily backups.
- **Rounding**: Python rounds halves to the even number. `round_ties_even` does the same.
- **Text**: Python and Rust differ in what counts as a space, a digit or a word character in patterns. The comparison has names
  and orders with letters from other languages for that.

- **Found in today's server**: a damaged `settings.json` counts as if nothing was chosen, and a damaged `auth.json` as if nobody had
  signed in. The next change then writes over the damaged file, where the constitution wants it kept aside. The owner approved fixing
  that on `dev` on 2026-12-30 (FR-004), and the new server does the same.

**Rejected**: a new format or version number. It would break going back.

## 8. Comparing

**Decision**: three layers, described in [contracts/comparison.md](./contracts/comparison.md).

1. **Recordings of rules**: while today's 497 tests run, what goes in and comes out of the rules is written to files. Rust's tests
   read them. They stay when today's server is gone.
2. **Both servers running**: the same data folder, requests and made-up printer, Bambu account and GitHub. Addresses for all of
   these can already be set from outside, so today's server needs no change.
3. **Beside each other on the P2S**, once, at the end.

**What differs by nature** is random ids, sign-in tokens and times. Ids are matched by where they first appear. Times have to be
within 2 seconds. Nothing else is overlooked: it's the same or on the list of accepted differences.

**The page's types**: recorded answers are written as TypeScript values, and the page's own checker compares them with
`web/src/types.ts`. That needs no package, and also finds where that file is wrong today.

## 9. The container

**Decision**: built in two steps from `server/Dockerfile`: the official Rust container compiles, and a plain Debian one gets the
result with Tesseract, `pdftotext`, `ca-certificates` and `tzdata`.

**Tested**: with a stand-in built the same way, a computer that had nothing yet took it ready-made from a registry and compiled
nothing, using the kind of cache that releases have today.

- **Each kind of processor is built on its own kind.** Compiling for one on the other gives steps that differ, so owners'
  computers wouldn't recognize the ready-made ones and would compile. GitHub has machines of both kinds.
- **File permissions count.** With a `umask` that lets a group write, as many Linux computers have, a computer compiles instead.
  1.6.2's helper unpacks files that way, so the build sets them itself before anything else looks at the files.
- **Without the download** it compiled in 18 seconds, before our own code, plus fetching a Rust container of 1.1 GB unpacked. It
  used up to 1.8 GB of memory, files included. SC-009 allows 15 minutes and the helper 30, so there's room, but a small computer
  such as a Raspberry Pi hasn't been tried.
- The published container named `latest` is what computers look at. A test release MUST NOT move it.

**Measured** with `compare/update.sh`, on a Mac mini with 10 cores: from nothing it takes 60 seconds with compiling, and 12 with the
ready-made containers from a registry beside it (SC-009 allows 15 minutes). An update from the page to it takes 20 seconds, and one from
1.6.1 to 1.6.2 takes 22. There's less to download than for 1.6.2: 84 MB instead of 101 (SC-008).

**Not tested**: the whole path through GitHub with both kinds of processors. The test release does that.

## 10. Updating from an earlier release

Read in `update.sh` and `setup.sh`, as they are in 1.6.1:

- The old helper builds with the new release's `compose.yaml`, then runs the new `setup.sh`. So the container, its command and its
  health check can all change without the helper knowing.
- It needs the same two container names, `app/dist` in the same place, and an answer at `/api/ping`. All stay.
- Going back resets the files and gives the old containers their names back. Nothing there depends on Python.
- `setup.sh` and `passkey.sh` run Python in the container in one place each. Both become commands of the new program.

## 11. Test releases

**Decision**: a tag such as `v1.7.0-test.1`, marked as a pre-release on GitHub, made by `release.sh --test` from `rust`. It has the
finished page in it, and moves neither `main` nor the container named `latest`.

**Why**: checked in the code, neither the page nor the helper offers it. The page skips pre-releases, and GitHub's own "latest"
does too. On a test release the page can't tell its version, so "Install" is off, and testers go on or back with two commands.

## 12. `printshop-rust.local`

**Decision**: the new server with a made-up library, projects and printer, on port 8094, set up by a script like `dev-site.sh` with
a certificate of its own. The port is free. It's made once the server can show the page.
