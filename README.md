<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>abgeordnetenwatch.de: German Parliaments</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The members of the German parliaments, how they
voted, and their side jobs, from abgeordnetenwatch.de. [More](docs/abgeordnetenwatch.md).

```sql
SELECT * FROM abgeordnetenwatch_periods() LIMIT 10
```

```sh
bazel build //:abgeordnetenwatch   # bazel-bin/abgeordnetenwatch.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
