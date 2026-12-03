# nascred

Signs a Windows logon in to the NAS: it writes the NelsonNAS credential for that logon only, from
OpenBao's `nas/automation`, and proves it with a read. home-sync signs in each half of a desktop logon
with it, and log-ship, a task with a logon of its own when it runs with the PC's password, signs in
that logon ([AHT-181](https://openproject.home.romaine.life/wp/AHT-181)). Windows only; it reads the
password through [nas-admin](https://forgejo.romaine.life/romaine-life/nas-admin).

It was at-home-tools' `nascred` package until shared packages got repositories of their own
([AGT-85](https://openproject.home.romaine.life/wp/AGT-85),
[AHT-258](https://openproject.home.romaine.life/wp/AHT-258)).

## Using it

```text
require forgejo.romaine.life/romaine-life/nascred v0.1.0
```

```go
import "forgejo.romaine.life/romaine-life/nascred"
```

## Testing

The Go has no tests of its own; its users test its sign-in. The Rust crate's are below.

## The Rust crate

`rust/` is the package in Rust (ATT-83, part of ATT-52), its library named `nascred`; the Go
stays until its last user (home-sync, log-ship) has converted. `SignIn` (`signed_in`, `run`,
`await_read`), `RETRY`, `is_final` (Final) and `password` (nas-admin's `password_ctx`) build
everywhere; `exists`, `write` and `desktop` are Windows only, as the Go is. `SignIn`'s clock is
`std::time::Instant` where Go's is `time.Time`.

Where it differs from the Go, by design: a password holding a NUL is refused with an error
where Go's `StringToUTF16` panics.

`compare_record_windows_test.go` records the Go's sign-in over 4,500 generated cases (stand-in
reads, writes, OpenBao answers and clock; every call in order and the answer) into
`compare/cases.jsonl` when `NASCRED_RECORD` is set (`NASCRED_RECORD=1 go test -run
TestRecordForRust .`), and the crate's `src/compare.rs` checks them on every `cargo test`.
`side_by_side_windows_test.go` compares `exists` and `desktop` with the Go's on the logon it
runs in, when `NASCRED_SIDE_BY_SIDE` names the built `rust/examples/side_by_side.rs`; `write`
is not run there, since it would replace that logon's credential, and its credential is
checked field by field against the Go's in the crate's tests.

## Shipping

A library: the `release-module` topic in
[pipeline-templates](https://forgejo.romaine.life/romaine-life/pipeline-templates)' `fleet.json`
tags each merge that changes the code, and every fleet repository whose `go.mod` requires it
gets a take-up. Forgejo pushes it to its public GitHub copy, which `proxy.golang.org` serves to
builds outside CI.
