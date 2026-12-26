//! abgeordnetenwatch.de: German Parliaments. sources.rs has what the functions ask for and their columns, and
//! json.rs their implementation.

mod http;
mod json;
mod pages;
mod sources;
mod time;
mod value;

use json::Read;

dbdcx::export! {
    table "abgeordnetenwatch_periods" => Read<sources::Periods>,
    table "abgeordnetenwatch_polls" => Read<sources::Polls>,
    table "abgeordnetenwatch_votes" => Read<sources::Votes>,
    table "abgeordnetenwatch_mandates" => Read<sources::Mandates>,
    table "abgeordnetenwatch_politicians" => Read<sources::Politicians>,
    table "abgeordnetenwatch_sidejobs" => Read<sources::Sidejobs>,
}
