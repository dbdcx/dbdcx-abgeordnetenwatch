//! The functions: what they ask the source for, and their columns.

use dbdcx::Error;
use dbdcx::arrow_array::Array;
use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::Date64Type;
use dbdcx::functions::Metadata;

use crate::http::Url;
use crate::json::{PAGE_SIZE, Source};
use crate::value::{Column, Type};

/// A date as `YYYY-MM-DD`; None if it is NULL.
fn date(call: &Metadata, position: usize) -> Result<Option<String>, Error> {
    let argument = call.constant_argument(position)?;
    if argument.is_null(0) {
        return Ok(None);
    }
    let date = argument.as_primitive::<Date64Type>().value_as_date(0);
    Ok(Some(date.ok_or("the date is out of range")?.to_string()))
}

/// The entities of a type. Their number is that of a page, and the pages add where they begin.
fn entities(name: &str) -> Url {
    Url::new(format!("https://api.abgeordnetenwatch.de/api/v2/{name}")).with("range_end", PAGE_SIZE)
}

/// Legislatures and elections of the parliaments
pub struct Periods;

impl Source for Periods {
    const COLUMNS: &'static [Column] = &[
        ("id", "/id", Type::BigInt),
        ("label", "/label", Type::Varchar),
        ("type", "/type", Type::Varchar),
        ("parliament_id", "/parliament/id", Type::BigInt),
        ("parliament", "/parliament/label", Type::Varchar),
        ("election_date", "/election_date", Type::Date),
        ("start_date", "/start_date_period", Type::Date),
        ("end_date", "/end_date_period", Type::Date),
        ("url", "/abgeordnetenwatch_url", Type::Varchar),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(entities("parliament-periods"))
    }
}

/// Roll call votes of the parliaments
pub struct Polls;

impl Source for Polls {
    const COLUMNS: &'static [Column] = &[
        ("id", "/id", Type::BigInt),
        ("label", "/label", Type::Varchar),
        ("date", "/field_poll_date", Type::Date),
        ("accepted", "/field_accepted", Type::Boolean),
        ("period_id", "/field_legislature/id", Type::BigInt),
        ("period", "/field_legislature/label", Type::Varchar),
        ("topics", "/field_topics", Type::Json),
        ("committees", "/field_committees", Type::Json),
        ("introduction", "/field_intro", Type::Varchar),
        ("url", "/abgeordnetenwatch_url", Type::Varchar),
    ];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(entities("polls").with_optional("field_legislature", call.optional_integer_argument(0)?))
    }
}

/// How each member voted in a roll call vote
pub struct Votes;

impl Source for Votes {
    const COLUMNS: &'static [Column] = &[
        ("id", "/id", Type::BigInt),
        ("poll_id", "/poll/id", Type::BigInt),
        ("poll", "/poll/label", Type::Varchar),
        ("mandate_id", "/mandate/id", Type::BigInt),
        ("mandate", "/mandate/label", Type::Varchar),
        ("group_id", "/fraction/id", Type::BigInt),
        ("group_name", "/fraction/label", Type::Varchar),
        ("vote", "/vote", Type::Varchar),
        ("reason_no_show", "/reason_no_show", Type::Varchar),
    ];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(entities("votes").with("poll", call.integer_argument(0)?))
    }
}

/// Mandates in the parliaments
pub struct Mandates;

impl Source for Mandates {
    const COLUMNS: &'static [Column] = &[
        ("id", "/id", Type::BigInt),
        ("label", "/label", Type::Varchar),
        ("type", "/type", Type::Varchar),
        ("politician_id", "/politician/id", Type::BigInt),
        ("politician", "/politician/label", Type::Varchar),
        ("period_id", "/parliament_period/id", Type::BigInt),
        ("period", "/parliament_period/label", Type::Varchar),
        ("start_date", "/start_date", Type::Date),
        ("end_date", "/end_date", Type::Date),
        ("constituency", "/electoral_data/constituency/label", Type::Varchar),
        (
            "constituency_result",
            "/electoral_data/constituency_result",
            Type::Double,
        ),
        ("electoral_list", "/electoral_data/electoral_list/label", Type::Varchar),
        ("list_position", "/electoral_data/list_position", Type::BigInt),
        ("mandate_won", "/electoral_data/mandate_won", Type::Varchar),
        ("group_memberships", "/fraction_membership", Type::Json),
        ("info", "/info", Type::Varchar),
    ];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(entities("candidacies-mandates").with_optional("parliament_period", call.optional_integer_argument(0)?))
    }
}

/// Politicians with a profile
pub struct Politicians;

impl Source for Politicians {
    const COLUMNS: &'static [Column] = &[
        ("id", "/id", Type::BigInt),
        ("name", "/label", Type::Varchar),
        ("first_name", "/first_name", Type::Varchar),
        ("last_name", "/last_name", Type::Varchar),
        ("title", "/field_title", Type::Varchar),
        ("sex", "/sex", Type::Varchar),
        ("year_of_birth", "/year_of_birth", Type::BigInt),
        ("party_id", "/party/id", Type::BigInt),
        ("party", "/party/label", Type::Varchar),
        ("education", "/education", Type::Varchar),
        ("occupation", "/occupation", Type::Varchar),
        ("residence", "/residence", Type::Varchar),
        ("questions", "/statistic_questions", Type::BigInt),
        ("questions_answered", "/statistic_questions_answered", Type::BigInt),
        ("wikidata_id", "/qid_wikidata", Type::Varchar),
        ("url", "/abgeordnetenwatch_url", Type::Varchar),
    ];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(entities("politicians")
            .with_optional("party", call.optional_integer_argument(0)?)
            .with_optional("last_name[cn]", call.optional_string_argument(1)?))
    }
}

/// Side jobs of members, with their income
pub struct Sidejobs;

impl Source for Sidejobs {
    const COLUMNS: &'static [Column] = &[
        ("id", "/id", Type::BigInt),
        ("label", "/label", Type::Varchar),
        ("organization_id", "/sidejob_organization/id", Type::BigInt),
        ("organization", "/sidejob_organization/label", Type::Varchar),
        ("mandates", "/mandates", Type::Json),
        ("category", "/category", Type::Varchar),
        ("income", "/income", Type::Double),
        ("income_level", "/income_level", Type::Varchar),
        ("income_total", "/income_total", Type::Double),
        ("interval", "/interval", Type::Varchar),
        ("city", "/field_city/label", Type::Varchar),
        ("country", "/field_country/label", Type::Varchar),
        ("topics", "/field_topics", Type::Json),
        ("title_addition", "/job_title_extra", Type::Varchar),
        ("additional_information", "/additional_information", Type::Varchar),
        ("changed", "/data_change_date", Type::Date),
    ];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(entities("sidejobs").with_optional("data_change_date[gte]", date(call, 0)?))
    }
}
