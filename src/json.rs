//! Table functions that read the pages of a JSON API.

use std::marker::PhantomData;

use dbdcx::Error;
use dbdcx::arrow_buffer::Buffer;
use dbdcx::functions::{Description, Function, HostContext, Metadata, RunContext, Unit, Work, Worker};
use dbdcx::runtime::logging::Level;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::http::{self, Url, log};
use crate::pages::Pages;
use crate::value::{self, BatchBuilder, Cell, Column, Type};

/// What a function asks for, and the columns of its rows.
pub trait Source: 'static {
    const COLUMNS: &'static [Column];

    /// The URL for the arguments of a call.
    fn url(call: &Metadata) -> Result<Url, Error>;
}

pub struct Read<S>(PhantomData<S>);

impl<S: Source> Function for Read<S> {
    /// The columns are known, so planning needs no requests, and no arguments: SQL can compute them later, e.g.
    /// `now()` or an array.
    async fn describe_call(_: &Metadata, _: &HostContext) -> Result<Description, Error> {
        Ok(Description {
            progress: Unit::Rows,
            ..Description::from_schema(&value::schema(S::COLUMNS))?
        })
    }

    async fn run(call: &Metadata, cx: &mut RunContext) -> Result<(), Error> {
        let work = Work::new(read::<S>).constant_state(call.bytes());
        cx.yield_work(work.produces_output()).await?;
        Ok(())
    }
}

/// The records of a page
pub const PAGE_SIZE: u64 = 1000;

async fn read<S: Source>(call: &Buffer, worker: &mut Worker) -> Result<Vec<u8>, Error> {
    let url = S::url(&Metadata::parse(call.to_vec())?)?;
    let mut pages = Pages::new(worker.host(), url, PAGE_SIZE);
    let mut batch = BatchBuilder::new(S::COLUMNS);
    let mut rows = 0;
    while let Some(body) = pages.next().await? {
        let records = answer(&body)?.data;
        pages.count(records.len() as u64);
        rows += records.len();
        emit(records, S::COLUMNS, &mut batch, worker).await?;
    }
    log(Level::Trace, "read", json!({"rows": rows}));
    Ok(Vec::new())
}

#[derive(Deserialize)]
struct Answer<'a> {
    #[serde(borrow)]
    data: Vec<&'a RawValue>,
}

fn answer(body: &[u8]) -> Result<Answer<'_>, Error> {
    let error = |_| Error::new(format!("the source did not answer a list: {}", http::excerpt(body)));
    serde_json::from_slice(body).map_err(error)
}

/// Emits the rows of records. They are parsed one by one, so mostly their text is in memory.
async fn emit(
    records: Vec<&RawValue>,
    columns: &[Column],
    batch: &mut BatchBuilder,
    worker: &mut Worker,
) -> Result<(), Error> {
    for record in records {
        let record = serde_json::from_str(record.get()).map_err(|e| Error::new(e.to_string()))?;
        batch.add(cells(&record, columns));
        if batch.is_full() {
            batch.emit(worker).await?;
        }
    }
    batch.emit(worker).await
}

/// The values of a record, in the order of the columns.
fn cells<'a>(record: &'a Value, columns: &[Column]) -> Vec<Cell<'a>> {
    let value = |(_, path, kind): &Column| match record.pointer(path)? {
        Value::Null => None,
        Value::String(text) if *kind != Type::Json => Some(text.as_str().into()),
        value => Some(value.to_string().into()),
    };
    columns.iter().map(value).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_texts() {
        let record = json!({"a": "ä \"b\"", "b": 1.5, "c": null, "d": {"e": [1, 2]}});
        let columns = ["/a", "/b", "/c", "/d/e", "/d/f", "/a/b"].map(|path| ("", path, Type::Varchar));
        let expected = [Some("ä \"b\""), Some("1.5"), None, Some("[1,2]"), None, None];
        let cells = cells(&record, &columns);
        assert_eq!(cells.iter().map(|cell| cell.as_deref()).collect::<Vec<_>>(), expected);
    }

    #[test]
    fn another_answer_is_an_error() {
        let message = answer(b"<html>").err().unwrap().0;
        assert_eq!(message, "the source did not answer a list: <html>");
    }
}
