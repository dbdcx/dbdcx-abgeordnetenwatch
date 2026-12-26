# abgeordnetenwatch

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The members of the German parliaments, how they
voted, and their side jobs, from abgeordnetenwatch.de.

| Function | |
| --- | --- |
| [`abgeordnetenwatch_periods`](#abgeordnetenwatch_periods) | Legislatures and elections of the parliaments |
| [`abgeordnetenwatch_polls`](#abgeordnetenwatch_polls) | Roll call votes of the parliaments |
| [`abgeordnetenwatch_votes`](#abgeordnetenwatch_votes) | How each member voted in a roll call vote |
| [`abgeordnetenwatch_mandates`](#abgeordnetenwatch_mandates) | Mandates in the parliaments |
| [`abgeordnetenwatch_politicians`](#abgeordnetenwatch_politicians) | Politicians with a profile |
| [`abgeordnetenwatch_sidejobs`](#abgeordnetenwatch_sidejobs) | Side jobs of members, with their income |

An argument that is left out or NULL has its default.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://api.abgeordnetenwatch.de`. The source allows requests from
other origins (CORS), so browsers can read it, and needs no key.

## Functions

### abgeordnetenwatch_periods

`abgeordnetenwatch_periods()`: Legislatures and elections of the parliaments.

```sql
SELECT * FROM abgeordnetenwatch_periods() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `id` | bigint | Id, which other functions take as `period`. |
| `label` | varchar | Name, e.g. Bundestag 2025 - 2029. |
| `type` | varchar | `legislature` or `election`. |
| `parliament_id` | bigint | Id of the parliament. |
| `parliament` | varchar | The parliament, e.g. Bundestag. |
| `election_date` | date | Day of the election. |
| `start_date` | date | First day. |
| `end_date` | date | Last day. |
| `url` | varchar | The page on abgeordnetenwatch.de. |

### abgeordnetenwatch_polls

`abgeordnetenwatch_polls(period => …)`: Roll call votes of the parliaments.

```sql
SELECT * FROM abgeordnetenwatch_polls(161) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `period` | bigint | all | id of the legislature (from abgeordnetenwatch_periods) |

| Column | Type | |
| --- | --- | --- |
| `id` | bigint | Id, which `abgeordnetenwatch_votes` takes. |
| `label` | varchar | What the vote was about. |
| `date` | date | Day of the vote. |
| `accepted` | boolean | Whether it was accepted. |
| `period_id` | bigint | Id of the legislature. |
| `period` | varchar | The legislature, e.g. Bundestag 2025 - 2029. |
| `topics` | json | The topics, with id and label. |
| `committees` | json | The committees, with id and label. |
| `introduction` | varchar | Text about the vote, HTML. |
| `url` | varchar | The page on abgeordnetenwatch.de. |

### abgeordnetenwatch_votes

`abgeordnetenwatch_votes(poll)`: How each member voted in a roll call vote.

```sql
SELECT * FROM abgeordnetenwatch_votes(6846) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `poll` | bigint | required | id of the roll call vote (from abgeordnetenwatch_polls) |

| Column | Type | |
| --- | --- | --- |
| `id` | bigint | Id of the vote. |
| `poll_id` | bigint | Id of the roll call vote. |
| `poll` | varchar | What it was about. |
| `mandate_id` | bigint | Id of the mandate. |
| `mandate` | varchar | The member and the legislature. |
| `group_id` | bigint | Id of the parliamentary group. |
| `group_name` | varchar | The parliamentary group and the legislature. |
| `vote` | varchar | `yes`, `no`, `abstain` or `no_show`. |
| `reason_no_show` | varchar | Why the member did not vote. |

### abgeordnetenwatch_mandates

`abgeordnetenwatch_mandates(period => …)`: Mandates in the parliaments.

```sql
SELECT * FROM abgeordnetenwatch_mandates(161) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `period` | bigint | the current mandates of all parliaments | id of the legislature or election (from abgeordnetenwatch_periods) |

| Column | Type | |
| --- | --- | --- |
| `id` | bigint | Id of the mandate. |
| `label` | varchar | The member and the legislature. |
| `type` | varchar | `mandate` or `candidacy`. |
| `politician_id` | bigint | Id of the politician. |
| `politician` | varchar | Name of the politician. |
| `period_id` | bigint | Id of the legislature or election. |
| `period` | varchar | The legislature or election. |
| `start_date` | date | First day, if it is not that of the legislature. |
| `end_date` | date | Last day, if it is not that of the legislature. |
| `constituency` | varchar | The constituency. |
| `constituency_result` | double | Result in the constituency, percent. |
| `electoral_list` | varchar | The electoral list. |
| `list_position` | bigint | Position on the list. |
| `mandate_won` | varchar | How the mandate was won, e.g. constituency, list or moved_up. |
| `group_memberships` | json | The parliamentary groups, with their dates. |
| `info` | varchar | Remarks, in German. |

### abgeordnetenwatch_politicians

`abgeordnetenwatch_politicians(party => …, last_name => …)`: Politicians with a profile.

```sql
SELECT * FROM abgeordnetenwatch_politicians(last_name => 'Merz') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `party` | bigint | all | id of the party, e.g. 1 for the SPD: `party_id` of other rows |
| `last_name` | varchar |  | last name, or a part of it |

| Column | Type | |
| --- | --- | --- |
| `id` | bigint | Id of the politician. |
| `name` | varchar | Name. |
| `first_name` | varchar | First name. |
| `last_name` | varchar | Last name. |
| `title` | varchar | Title, e.g. Dr. |
| `sex` | varchar | `m`, `f` or another value, as the source has it. |
| `year_of_birth` | bigint | Year of birth. |
| `party_id` | bigint | Id of the party. |
| `party` | varchar | The party. |
| `education` | varchar | Education, in German. |
| `occupation` | varchar | Occupation, in German. |
| `residence` | varchar | Place of residence. |
| `questions` | bigint | Questions asked on the website. |
| `questions_answered` | bigint | Questions answered. |
| `wikidata_id` | varchar | Id in Wikidata. |
| `url` | varchar | The page on abgeordnetenwatch.de. |

### abgeordnetenwatch_sidejobs

`abgeordnetenwatch_sidejobs(since => …)`: Side jobs of members, with their income.

```sql
SELECT * FROM abgeordnetenwatch_sidejobs('2026-01-01') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `since` | varchar |  | only those that changed on this date or later, e.g. 2026-01-01 |

| Column | Type | |
| --- | --- | --- |
| `id` | bigint | Id of the side job. |
| `label` | varchar | The job, in German. |
| `organization_id` | bigint | Id of the organization. |
| `organization` | varchar | The organization. |
| `mandates` | json | The mandates of the member, with id and label. |
| `category` | varchar | Number of the category. |
| `income` | double | Income, EUR. |
| `income_level` | varchar | Level of the income, in older legislatures. |
| `income_total` | double | Total income, EUR. |
| `interval` | varchar | How often it is paid. |
| `city` | varchar | City of the organization. |
| `country` | varchar | Country of the organization. |
| `topics` | json | The topics, with id and label. |
| `title_addition` | varchar | Addition to the job, in German. |
| `additional_information` | varchar | Remarks, HTML. |
| `changed` | date | Day of the last change. |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

Answers have pages of up to 1000 records. The first page is asked for alone, then up to 4 at a time, until one is not
full. Records are parsed one by one. The source allows 30 requests and then refuses more for some minutes, with the
status 429. All politicians are more pages than that, so ask for a party or a name, or use a `LIMIT`.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:abgeordnetenwatch` builds `bazel-bin/abgeordnetenwatch.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The data:

| Source | License | Attribution |
| --- | --- | --- |
| [abgeordnetenwatch.de](https://www.abgeordnetenwatch.de/api) | CC0 1.0 | none required; abgeordnetenwatch.de |
