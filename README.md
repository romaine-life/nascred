# nascred

Signs a Windows logon in to the NAS: it writes the NelsonNAS credential for that logon only, from
OpenBao's `nas/automation`, and proves it with a read. home-sync signs in each half of a desktop logon
with it, and log-ship, a task with a logon of its own when it runs with the PC's password, signs in
that logon ([AHT-181](https://openproject.home.romaine.life/wp/AHT-181)). It reads the password
through [nas-admin](https://forgejo.romaine.life/ix/nas-admin).

It was at-home-tools' `nascred` package until shared packages got repositories of their own
([AGT-85](https://openproject.home.romaine.life/wp/AGT-85),
[AHT-258](https://openproject.home.romaine.life/wp/AHT-258)), then a Go package with this Rust crate
beside it (ATT-83) until log-ship, its last Go user, became Rust
([LOGSHIP-2](https://openproject.home.romaine.life/wp/LOGSHIP-2)). Its Go releases (up to v0.1.12)
keep their tags.

## Using it

```toml
nascred = { git = "https://forgejo.romaine.life/romaine-life/nascred", tag = "<the latest release tag>" }
```

`SignIn` (`signed_in`, `run`, `await_read`), `RETRY`, `is_final` and `password` (nas-admin's
`password_ctx`) build everywhere; `exists`, `write` and `desktop` are Windows only. A password
holding a NUL is refused with an error.

## Testing

`cargo test`.

## Shipping

A library: the `release-module` topic in
[pipeline-templates](https://forgejo.romaine.life/romaine-life/pipeline-templates)' `fleet.json`
tags each merge that changes the code, and programs take it by that git tag.
