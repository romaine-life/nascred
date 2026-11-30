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

It has no tests of its own; its users test its sign-in.

## Shipping

A library: the `release-module` topic in
[pipeline-templates](https://forgejo.romaine.life/romaine-life/pipeline-templates)' `fleet.json`
tags each merge that changes the code, and every fleet repository whose `go.mod` requires it
gets a take-up. Forgejo pushes it to its public GitHub copy, which `proxy.golang.org` serves to
builds outside CI.
