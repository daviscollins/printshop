# Security Review of the New Server

Done on 2026-12-30 for T089, before packaging. It covers the web server, visitors and signing in, certificates, saving files, uploads and
unpacking, the printer's protocol, and what's asked of other websites. Whatever changes one of those later is reviewed again.

## Found and fixed

Each was tried first, and has a test that failed before.

| What could happen | Now | Test |
|---|---|---|
| A 3MF of 2 MB with hundreds of files for color changes used more than 3 GB of memory. It can come with a model from the owner's Ideas collection, which a stranger made | 20 MB of them are read at most, and the rest is left out | `threemf.rs`: `many_small_files_dont_add_up` |
| Strangers at the public address could take all 256 connections by sending slowly. The owner couldn't get in then, not even at home | Strangers get 128 at most, and one who's refused doesn't keep a connection by still sending | `access.rs`: `strangers_leave_room_for_everyone_else` |
| A small PDF can hold text without end, and all of it was kept in memory | An order with more than 20 MB of text is refused | `order_text.rs`: `another_program` |
| When a sign-in couldn't be saved, as with a full disk, and the owner then ran `passkey.sh reset`, the next change could bring guests back | What `passkey.sh` wrote counts | `files.rs`: `starting_over_counts_even_after_a_save_that_failed` |

## Looked at and kept

- **A 3MF with a million files in it** takes about six times its own size in memory while its list is read. With the largest file that's
  taken, 300 MB, that's almost 2 GB. It would have to be as big as the largest models there are, so it isn't worth reading ZIP files ourselves.
- **Reading screenshots and PDFs** happens in the same container as the data, as today. Only the owner can send one.
- **Everyone at home is the owner**, as today. Other websites can't use that, because of the host name and the `X-Printshop` header.
- **Pictures and files for ideas** may be redirected to another address. The firewall of the container keeps that away from anything at
  home, and what comes back has to be a picture or a 3MF.
- **The first connection to a printer** trusts whichever answers at the address that the owner entered, as today. After that, only the
  same certificate gets the access code.

## What keeps it so

- Only `access.rs` can make an `Owner`, and nothing that's the owner's can be called without one.
- `answer_list.rs` compares the routes with [http-routes.md](./contracts/http-routes.md).
- `compare/visitors.py` asks a running server for all of it as the owner, a guest and a stranger, and looks for 25 marked secrets in the
  answers and the log. `compare/test_compare.py` opens something on purpose in seven ways, and checks that it's noticed.
- `cargo audit` runs with every check, `unsafe` code is forbidden, and `PACKAGES.md` has a reason for each package.
