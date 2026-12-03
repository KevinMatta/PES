//! Output format of the pipeline: CSV with a header, one line per region.

use std::collections::BTreeMap;

#[must_use]
pub fn render(totals: &BTreeMap<String, i128>) -> String {
    let mut out = String::from("region,total_cents\n");
    for (region, total) in totals {
        out.push_str(&format!("{region},{total}\n"));
    }
    out
}
