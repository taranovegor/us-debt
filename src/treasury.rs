use anyhow::{Context, Result};
use serde::Deserialize;

use crate::HTTP_TIMEOUT;

const DEBT_URL: &str = "https://api.fiscaldata.treasury.gov/services/api/fiscal_service/v2/accounting/od/debt_to_penny?sort=-record_date&page%5Bsize%5D=1";

#[derive(Deserialize)]
struct Accounting {
    data: Vec<Record>,
}

#[derive(Deserialize)]
struct Record {
    tot_pub_debt_out_amt: String,
}

/// Returns the latest published total debt in whole dollars, cents dropped.
pub fn fetch_current_debt() -> Result<u64> {
    let accounting: Accounting = ureq::get(DEBT_URL)
        .config()
        .timeout_global(Some(HTTP_TIMEOUT))
        .build()
        .call()
        .context("cannot fetch the debt from the US Treasury")?
        .body_mut()
        .read_json()
        .context("cannot parse the US Treasury response")?;
    let record = accounting
        .data
        .first()
        .context("the US Treasury returned no records")?;
    parse_whole_dollars(&record.tot_pub_debt_out_amt)
}

fn parse_whole_dollars(amount: &str) -> Result<u64> {
    let dollars = amount
        .split_once('.')
        .map_or(amount, |(dollars, _)| dollars);
    dollars
        .parse()
        .with_context(|| format!("invalid debt amount {amount:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_cents() {
        assert_eq!(
            parse_whole_dollars("40867328461903.86").unwrap(),
            40_867_328_461_903
        );
        assert_eq!(parse_whole_dollars("42").unwrap(), 42);
    }

    #[test]
    fn rejects_non_numeric_amount() {
        assert!(parse_whole_dollars("null").is_err());
    }
}
